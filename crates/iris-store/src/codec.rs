use std::path::{Path, PathBuf};

use iris_domain::document::{BlockKind, ContentHash, Rect, TextHash};
use iris_domain::engine::{EngineId, Tier};
use iris_domain::glossary::GlossaryHash;
use iris_domain::language::LanguageCode;
use iris_domain::library::{DocumentFormat, SectionCondition, SectionKind};
use iris_domain::ports::StoreError;

const HASH_LEN: usize = 32;

const BLOCK_KINDS: [BlockKind; 11] = [
    BlockKind::Heading,
    BlockKind::Paragraph,
    BlockKind::ListItem,
    BlockKind::Caption,
    BlockKind::Footnote,
    BlockKind::Quote,
    BlockKind::Table,
    BlockKind::Figure,
    BlockKind::Code,
    BlockKind::Formula,
    BlockKind::Reference,
];
const TIERS: [Tier; 4] = [Tier::Basic, Tier::Medium, Tier::High, Tier::Max];
const DOCUMENT_FORMATS: [DocumentFormat; 7] = [
    DocumentFormat::Pdf,
    DocumentFormat::Docx,
    DocumentFormat::Epub,
    DocumentFormat::Odt,
    DocumentFormat::Markdown,
    DocumentFormat::Text,
    DocumentFormat::Html,
];
const SECTION_KINDS: [SectionKind; 3] =
    [SectionKind::Page, SectionKind::Chapter, SectionKind::Part];

pub(crate) fn block_kind_label(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Heading => "heading",
        BlockKind::Paragraph => "paragraph",
        BlockKind::ListItem => "list_item",
        BlockKind::Caption => "caption",
        BlockKind::Footnote => "footnote",
        BlockKind::Quote => "quote",
        BlockKind::Table => "table",
        BlockKind::Figure => "figure",
        BlockKind::Code => "code",
        BlockKind::Formula => "formula",
        BlockKind::Reference => "reference",
    }
}

pub(crate) fn tier_label(tier: Tier) -> &'static str {
    match tier {
        Tier::Basic => "basic",
        Tier::Medium => "medium",
        Tier::High => "high",
        Tier::Max => "max",
    }
}

pub(crate) fn document_format_label(format: DocumentFormat) -> &'static str {
    match format {
        DocumentFormat::Pdf => "pdf",
        DocumentFormat::Docx => "docx",
        DocumentFormat::Epub => "epub",
        DocumentFormat::Odt => "odt",
        DocumentFormat::Markdown => "markdown",
        DocumentFormat::Text => "text",
        DocumentFormat::Html => "html",
    }
}

pub(crate) const READ_CONDITION_LABEL: &str = "read";

const SECTION_CONDITIONS: [SectionCondition; 2] =
    [SectionCondition::Scanned, SectionCondition::Damaged];

pub(crate) fn section_condition_label(condition: SectionCondition) -> &'static str {
    match condition {
        SectionCondition::Scanned => "scanned",
        SectionCondition::Damaged => "damaged",
    }
}

pub(crate) fn parse_section_condition(raw: &str) -> Result<SectionCondition, StoreError> {
    parse_label(&SECTION_CONDITIONS, section_condition_label, raw)
}

pub(crate) fn section_kind_label(kind: SectionKind) -> &'static str {
    match kind {
        SectionKind::Page => "page",
        SectionKind::Chapter => "chapter",
        SectionKind::Part => "part",
    }
}

fn parse_label<T: Copy>(
    all: &[T],
    label: fn(T) -> &'static str,
    raw: &str,
) -> Result<T, StoreError> {
    all.iter()
        .copied()
        .find(|value| label(*value) == raw)
        .ok_or(StoreError::Corrupt)
}

pub(crate) fn parse_block_kind(raw: &str) -> Result<BlockKind, StoreError> {
    parse_label(&BLOCK_KINDS, block_kind_label, raw)
}

pub(crate) fn parse_tier(raw: Option<&str>) -> Result<Option<Tier>, StoreError> {
    raw.map(|raw| parse_label(&TIERS, tier_label, raw))
        .transpose()
}

pub(crate) fn parse_document_format(raw: &str) -> Result<DocumentFormat, StoreError> {
    parse_label(&DOCUMENT_FORMATS, document_format_label, raw)
}

pub(crate) fn parse_section_kind(raw: &str) -> Result<SectionKind, StoreError> {
    parse_label(&SECTION_KINDS, section_kind_label, raw)
}

pub(crate) fn parse_language(raw: &str) -> Result<LanguageCode, StoreError> {
    LanguageCode::parse(raw).map_err(|_| StoreError::Corrupt)
}

pub(crate) fn parse_engine_id(raw: &str) -> Result<EngineId, StoreError> {
    EngineId::new(raw).map_err(|_| StoreError::Corrupt)
}

fn fixed_hash(bytes: Vec<u8>) -> Result<[u8; HASH_LEN], StoreError> {
    bytes.try_into().map_err(|_| StoreError::Corrupt)
}

pub(crate) fn parse_text_hash(bytes: Vec<u8>) -> Result<TextHash, StoreError> {
    fixed_hash(bytes).map(TextHash::from_bytes)
}

pub(crate) fn parse_glossary_hash(bytes: Vec<u8>) -> Result<GlossaryHash, StoreError> {
    fixed_hash(bytes).map(GlossaryHash::from_bytes)
}

pub(crate) fn parse_content_hash(bytes: Vec<u8>) -> Result<ContentHash, StoreError> {
    fixed_hash(bytes).map(ContentHash::from_bytes)
}

pub(crate) fn path_text(path: &Path) -> Result<&str, StoreError> {
    path.to_str().ok_or(StoreError::Backend)
}

pub(crate) fn parse_path(raw: String) -> PathBuf {
    PathBuf::from(raw)
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RectColumns {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl RectColumns {
    pub(crate) fn of(rect: Option<Rect>) -> Self {
        rect.map_or_else(Self::default, |rect| Self {
            x: Some(f64::from(rect.x)),
            y: Some(f64::from(rect.y)),
            width: Some(f64::from(rect.width)),
            height: Some(f64::from(rect.height)),
        })
    }

    pub(crate) fn into_rect(self) -> Result<Option<Rect>, StoreError> {
        match (self.x, self.y, self.width, self.height) {
            (Some(x), Some(y), Some(width), Some(height)) => Ok(Some(Rect {
                x: narrow(x),
                y: narrow(y),
                width: narrow(width),
                height: narrow(height),
            })),
            (None, None, None, None) => Ok(None),
            _ => Err(StoreError::Corrupt),
        }
    }
}

fn narrow(value: f64) -> f32 {
    value as f32
}
