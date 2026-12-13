use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::language::LanguagePair;

const TERM_SEPARATOR: u8 = 0x1f;
const RECORD_SEPARATOR: u8 = 0x1e;
const KEEP_ORIGINAL_MARK: u8 = 0x00;
const TRANSLATE_MARK: u8 = 0x01;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GlossaryError {
    #[error("glossary term is blank")]
    BlankTerm,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rendering {
    Translate(String),
    KeepOriginal,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GlossaryTerm {
    source: String,
    rendering: Rendering,
}

impl GlossaryTerm {
    pub fn new(source: &str, rendering: Rendering) -> Result<Self, GlossaryError> {
        let source = source.split_whitespace().collect::<Vec<_>>().join(" ");
        if source.is_empty() {
            return Err(GlossaryError::BlankTerm);
        }
        Ok(Self { source, rendering })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn rendering(&self) -> &Rendering {
        &self.rendering
    }

    pub fn occurs_in(&self, text: &str) -> bool {
        self.matches_in(&text.to_lowercase())
    }

    fn matches_in(&self, lowered_text: &str) -> bool {
        let needle = self.source.to_lowercase();
        lowered_text.match_indices(&needle).any(|(start, found)| {
            let before = lowered_text[..start].chars().next_back();
            let after = lowered_text[start + found.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GlossaryHash([u8; 32]);

impl GlossaryHash {
    pub fn empty() -> Self {
        Self::of(&[])
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    fn of(sorted_terms: &[GlossaryTerm]) -> Self {
        let mut hasher = blake3::Hasher::new();
        for term in sorted_terms {
            hasher.update(term.source.to_lowercase().as_bytes());
            hasher.update(&[TERM_SEPARATOR]);
            match &term.rendering {
                Rendering::KeepOriginal => hasher.update(&[KEEP_ORIGINAL_MARK]),
                Rendering::Translate(target) => {
                    hasher.update(&[TRANSLATE_MARK]).update(target.as_bytes())
                }
            };
            hasher.update(&[RECORD_SEPARATOR]);
        }
        Self(*hasher.finalize().as_bytes())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glossary {
    pair: LanguagePair,
    terms: Vec<GlossaryTerm>,
}

impl Glossary {
    pub fn new(pair: LanguagePair, terms: Vec<GlossaryTerm>) -> Self {
        Self { pair, terms }
    }

    pub fn pair(&self) -> &LanguagePair {
        &self.pair
    }

    pub fn terms(&self) -> &[GlossaryTerm] {
        &self.terms
    }

    pub fn effective(global: &Glossary, document: &Glossary) -> Glossary {
        let overridden = |term: &GlossaryTerm| {
            document
                .terms
                .iter()
                .any(|own| own.source.to_lowercase() == term.source.to_lowercase())
        };
        let terms = global
            .terms
            .iter()
            .filter(|term| !overridden(term))
            .chain(document.terms.iter())
            .cloned()
            .collect();
        Glossary::new(global.pair.clone(), terms)
    }

    pub fn applied_to(&self, text: &str) -> AppliedGlossary {
        let lowered = text.to_lowercase();
        let mut terms: Vec<GlossaryTerm> = self
            .terms
            .iter()
            .filter(|term| term.matches_in(&lowered))
            .cloned()
            .collect();
        terms.sort_by_key(|term| term.source.to_lowercase());
        AppliedGlossary {
            hash: GlossaryHash::of(&terms),
            terms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedGlossary {
    terms: Vec<GlossaryTerm>,
    hash: GlossaryHash,
}

impl AppliedGlossary {
    pub fn terms(&self) -> &[GlossaryTerm] {
        &self.terms
    }

    pub fn hash(&self) -> GlossaryHash {
        self.hash
    }
}
