use iris_domain::document::Rect;
use iris_domain::events::FailureReason;
use iris_domain::library::{Block, BlockId, DocumentId, DocumentRecord};
use iris_domain::translation::{Display, Provenance, Timestamp};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockState {
    Untranslatable,
    Queued,
    Translating,
    Done,
    Failed(FailureReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentHealth {
    pub document_id: DocumentId,
    pub scanned: Vec<u32>,
    pub damaged: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockRegion {
    pub block_id: BlockId,
    pub region: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockView {
    pub block: Block,
    pub display: Display,
    pub provenance: Option<Provenance>,
    pub state: BlockState,
    pub edited_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shown {
    pub(crate) display: Display,
    pub(crate) provenance: Option<Provenance>,
    pub(crate) edited_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SectionView {
    pub document: DocumentRecord,
    pub section: u32,
    pub blocks: Vec<BlockView>,
    pub ocr_flag_below: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineHeading {
    pub block_id: BlockId,
    pub text: String,
    pub translation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionProgress {
    Unknown,
    Known { translated: u32, translatable: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionOverview {
    pub section: u32,
    pub headings: Vec<OutlineHeading>,
    pub progress: SectionProgress,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentOverview {
    pub document_id: DocumentId,
    pub sections: Vec<SectionOverview>,
}
