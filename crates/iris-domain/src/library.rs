use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::document::{
    BlockKind, ContentHash, Rect, SkipPolicy, TextHash, is_translatable_under, serves_as_context,
};
use crate::language::LanguageCode;
use crate::translation::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DocumentId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BlockId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocumentFormat {
    Pdf,
    Docx,
    Epub,
    Odt,
    Markdown,
    Text,
    Html,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SectionCondition {
    Scanned,
    Damaged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SectionKind {
    Page,
    Chapter,
    Part,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentInfo {
    pub content_hash: ContentHash,
    pub format: DocumentFormat,
    pub title: Option<String>,
    pub section_kind: SectionKind,
    pub section_count: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedBlock {
    pub kind: BlockKind,
    pub text: String,
    pub rect: Option<Rect>,
    pub ocr_confidence: Option<f32>,
}

pub const MIN_RENDER_WIDTH_PX: u32 = 200;
pub const MAX_RENDER_WIDTH_PX: u32 = 3000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedPage {
    pub png: Vec<u8>,
    pub width_px: u32,
    pub height_px: u32,
}

pub fn clamp_render_width(requested_px: u32) -> u32 {
    requested_px.clamp(MIN_RENDER_WIDTH_PX, MAX_RENDER_WIDTH_PX)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportStage {
    Opened { sections: u32 },
    Reading { section: u32, sample: u32 },
    Scanned { scanned: u32, sample: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewDocument {
    pub info: DocumentInfo,
    pub path: PathBuf,
    pub source_lang: Option<LanguageCode>,
    pub target_lang: LanguageCode,
    pub opened_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRecord {
    pub id: DocumentId,
    pub content_hash: ContentHash,
    pub format: DocumentFormat,
    pub title: Option<String>,
    pub path: PathBuf,
    pub section_kind: SectionKind,
    pub section_count: u32,
    pub source_lang: Option<LanguageCode>,
    pub target_lang: LanguageCode,
    pub last_section: u32,
    pub opened_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub id: BlockId,
    pub document_id: DocumentId,
    pub section: u32,
    pub order: u32,
    pub kind: BlockKind,
    pub text: String,
    pub text_hash: TextHash,
    pub rect: Option<Rect>,
    pub ocr_confidence: Option<f32>,
}

impl Block {
    pub fn is_translatable(&self, policy: SkipPolicy) -> bool {
        is_translatable_under(policy, self.kind, &self.text)
    }

    pub fn serves_as_context(&self) -> bool {
        serves_as_context(self.kind, &self.text)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct DocumentPassword(String);

impl DocumentPassword {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for DocumentPassword {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DocumentPassword(..)")
    }
}
