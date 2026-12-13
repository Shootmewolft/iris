use serde::{Deserialize, Serialize};

use crate::document::BlockKind;
use crate::library::{BlockId, DocumentId};

pub const MIN_QUERY_CHARS: usize = 2;
pub const MAX_SEARCH_HITS: u32 = 100;
pub const CANDIDATE_FACTOR: u32 = 3;
pub const SNIPPET_CONTEXT_CHARS: usize = 60;

const FOLDED_SPACE: char = ' ';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MatchSide {
    Original,
    Translation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SearchScope {
    Document(DocumentId),
    Library,
}

impl SearchScope {
    pub fn document(self) -> Option<DocumentId> {
        match self {
            Self::Document(id) => Some(id),
            Self::Library => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SearchCandidate {
    pub document_id: DocumentId,
    pub section: u32,
    pub block_id: BlockId,
    pub side: MatchSide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SearchCoverage {
    pub indexed_sections: u32,
    pub total_sections: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchQuery(String);

impl SearchQuery {
    pub fn parse(raw: &str) -> Option<Self> {
        let folded = fold(raw);
        (folded.chars().count() >= MIN_QUERY_CHARS).then_some(Self(folded))
    }

    pub fn folded(&self) -> &str {
        &self.0
    }

    pub fn matches(&self, text: &str) -> bool {
        fold(text).contains(self.0.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Snippet {
    pub before: String,
    pub matched: String,
    pub after: String,
    pub clipped_start: bool,
    pub clipped_end: bool,
}

pub fn is_searchable(kind: BlockKind, text: &str) -> bool {
    !matches!(kind, BlockKind::Table | BlockKind::Figure) && !text.trim().is_empty()
}

pub fn fold(text: &str) -> String {
    folded_with_origins(text).0
}

pub fn snippet(text: &str, query: &SearchQuery, context_chars: usize) -> Option<Snippet> {
    let (folded, origins) = folded_with_origins(text);
    let byte = folded.find(query.folded())?;
    let start_folded = folded[..byte].chars().count();
    let end_folded = start_folded + query.folded().chars().count();
    let start = *origins.get(start_folded)?;
    let end = origins.get(end_folded - 1)? + 1;
    let chars: Vec<char> = text.chars().collect();
    let from = start.saturating_sub(context_chars);
    let to = end.saturating_add(context_chars).min(chars.len());
    Some(Snippet {
        before: chars[from..start].iter().collect(),
        matched: chars[start..end].iter().collect(),
        after: chars[end..to].iter().collect(),
        clipped_start: from > 0,
        clipped_end: to < chars.len(),
    })
}

fn folded_with_origins(text: &str) -> (String, Vec<usize>) {
    let mut folded = String::with_capacity(text.len());
    let mut origins = Vec::with_capacity(text.len());
    for (index, character) in text.chars().enumerate() {
        if character.is_whitespace() {
            if !folded.is_empty() && !folded.ends_with(FOLDED_SPACE) {
                folded.push(FOLDED_SPACE);
                origins.push(index);
            }
            continue;
        }
        for lower in base_letter(character).to_lowercase() {
            if !is_combining_mark(lower) {
                folded.push(lower);
                origins.push(index);
            }
        }
    }
    if folded.ends_with(FOLDED_SPACE) {
        folded.pop();
        origins.pop();
    }
    (folded, origins)
}

fn is_combining_mark(character: char) -> bool {
    matches!(
        character,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

fn base_letter(character: char) -> char {
    match character {
        'À'..='Å' | 'à'..='å' | 'Ā'..='ą' | 'Ǎ' | 'ǎ' => 'a',
        'Ç' | 'ç' | 'Ć'..='č' => 'c',
        'Ď'..='đ' => 'd',
        'È'..='Ë' | 'è'..='ë' | 'Ē'..='ě' => 'e',
        'Ĝ'..='ģ' => 'g',
        'Ĥ'..='ħ' => 'h',
        'Ì'..='Ï' | 'ì'..='ï' | 'Ĩ'..='ı' | 'Ǐ' | 'ǐ' => 'i',
        'Ĵ' | 'ĵ' => 'j',
        'Ķ' | 'ķ' => 'k',
        'Ĺ'..='ł' => 'l',
        'Ñ' | 'ñ' | 'Ń'..='ň' => 'n',
        'Ò'..='Ö' | 'ò'..='ö' | 'Ō'..='ő' | 'Ǒ' | 'ǒ' => 'o',
        'Ŕ'..='ř' => 'r',
        'Ś'..='š' | 'Ș' | 'ș' => 's',
        'Ţ'..='ť' | 'Ț' | 'ț' => 't',
        'Ù'..='Ü' | 'ù'..='ü' | 'Ũ'..='ų' | 'Ǔ' | 'ǔ' => 'u',
        'Ŵ' | 'ŵ' => 'w',
        'Ý' | 'ý' | 'ÿ' | 'Ŷ' | 'ŷ' | 'Ÿ' => 'y',
        'Ź'..='ž' => 'z',
        other => other,
    }
}
