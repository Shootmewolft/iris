use serde::{Deserialize, Serialize};

use crate::library::DocumentId;
use crate::translation::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct NoteId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HighlightColor {
    Violet,
    Amber,
    Gray,
}

pub const HIGHLIGHT_COLORS: [HighlightColor; 3] = [
    HighlightColor::Violet,
    HighlightColor::Amber,
    HighlightColor::Gray,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TextSide {
    Translation,
    Original,
}

pub const TEXT_SIDES: [TextSide; 2] = [TextSide::Translation, TextSide::Original];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn is_empty(self) -> bool {
        self.end <= self.start
    }

    fn len(self) -> u32 {
        self.end.saturating_sub(self.start)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextAnchor {
    pub side: TextSide,
    pub span: Span,
    pub quote: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NoteTarget {
    Paragraph,
    Passage {
        anchor: TextAnchor,
        color: HighlightColor,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockAddress {
    pub section: u32,
    pub order: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewNote {
    pub document_id: DocumentId,
    pub block: BlockAddress,
    pub target: NoteTarget,
    pub text: String,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: NoteId,
    pub document_id: DocumentId,
    pub block: BlockAddress,
    pub target: NoteTarget,
    pub text: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Anchoring {
    Exact(Span),
    Moved(Span),
    Orphaned,
}

impl Anchoring {
    pub fn span(self) -> Option<Span> {
        match self {
            Self::Exact(span) | Self::Moved(span) => Some(span),
            Self::Orphaned => None,
        }
    }
}

pub fn quote_at(text: &str, span: Span) -> Option<String> {
    if span.is_empty() {
        return None;
    }
    let start = usize::try_from(span.start).ok()?;
    let len = usize::try_from(span.len()).ok()?;
    let quote: String = text.chars().skip(start).take(len).collect();
    (quote.chars().count() == len).then_some(quote)
}

pub fn reanchor(anchor: &TextAnchor, current: &str) -> Anchoring {
    if anchor.quote.is_empty() {
        return Anchoring::Orphaned;
    }
    if quote_at(current, anchor.span).as_deref() == Some(anchor.quote.as_str()) {
        return Anchoring::Exact(anchor.span);
    }
    let quote_len = char_count(&anchor.quote);
    current
        .match_indices(anchor.quote.as_str())
        .map(|(byte, _)| char_count(&current[..byte]))
        .min_by_key(|start| start.abs_diff(anchor.span.start))
        .map_or(Anchoring::Orphaned, |start| {
            Anchoring::Moved(Span {
                start,
                end: start.saturating_add(quote_len),
            })
        })
}

pub fn excerpt(text: &str, max_chars: usize) -> String {
    text.chars()
        .take(max_chars)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

fn char_count(text: &str) -> u32 {
    u32::try_from(text.chars().count()).unwrap_or(u32::MAX)
}
