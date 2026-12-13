use serde::{Deserialize, Serialize};

use crate::table::{TableGrid, grid_is_translatable};

const URL_SCHEMES: [&str; 3] = ["http://", "https://", "www."];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextHash([u8; 32]);

impl TextHash {
    pub fn of(text: &str) -> Self {
        let normalized = text.split_whitespace().collect::<Vec<_>>().join(" ");
        Self(*blake3::hash(normalized.as_bytes()).as_bytes())
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        blake3::Hash::from_bytes(self.0).to_hex().to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContentHash([u8; 32]);

impl ContentHash {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        blake3::Hash::from_bytes(self.0).to_hex().to_string()
    }
}

#[derive(Default)]
pub struct ContentHasher(blake3::Hasher);

impl ContentHasher {
    pub fn new() -> Self {
        Self(blake3::Hasher::new())
    }

    pub fn update(&mut self, chunk: &[u8]) {
        self.0.update(chunk);
    }

    pub fn finish(&self) -> ContentHash {
        ContentHash(*self.0.finalize().as_bytes())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockKind {
    Heading,
    Paragraph,
    ListItem,
    Caption,
    Footnote,
    Quote,
    Table,
    Figure,
    Code,
    Formula,
    Reference,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkipPolicy {
    pub code: bool,
    pub formula: bool,
    pub reference: bool,
    pub urls: bool,
}

impl Default for SkipPolicy {
    fn default() -> Self {
        Self {
            code: true,
            formula: true,
            reference: true,
            urls: true,
        }
    }
}

impl SkipPolicy {
    pub fn skips(self, kind: BlockKind) -> bool {
        match kind {
            BlockKind::Figure => true,
            BlockKind::Code => self.code,
            BlockKind::Formula => self.formula,
            BlockKind::Reference => self.reference,
            _ => false,
        }
    }
}

pub fn is_translatable(kind: BlockKind, text: &str) -> bool {
    is_translatable_under(SkipPolicy::default(), kind, text)
}

pub fn is_translatable_under(policy: SkipPolicy, kind: BlockKind, text: &str) -> bool {
    if policy.skips(kind) {
        return false;
    }
    match kind {
        BlockKind::Table => {
            TableGrid::from_json(text).is_ok_and(|grid| grid_is_translatable(&grid))
        }
        _ if policy.urls => has_translatable_words(text),
        _ => text
            .split_whitespace()
            .any(|word| word.chars().any(char::is_alphabetic)),
    }
}

pub fn serves_as_context(kind: BlockKind, text: &str) -> bool {
    !matches!(kind, BlockKind::Heading | BlockKind::Table) && is_translatable(kind, text)
}

pub(crate) fn has_translatable_words(text: &str) -> bool {
    text.split_whitespace()
        .any(|word| !is_url(word) && word.chars().any(char::is_alphabetic))
}

pub(crate) fn is_url(word: &str) -> bool {
    let lowered = word.to_ascii_lowercase();
    URL_SCHEMES.iter().any(|scheme| lowered.starts_with(scheme))
}
