use std::path::Path;

use async_trait::async_trait;
use thiserror::Error;

use crate::document::{Rect, TextHash};
use crate::engine::EngineDescriptor;
use crate::events::DomainEvent;
use crate::glossary::GlossaryTerm;
use crate::language::{LanguageCode, LanguagePair};
use crate::library::{
    Block, DocumentId, DocumentInfo, DocumentPassword, DocumentRecord, ExtractedBlock, NewDocument,
    RenderedPage, SectionCondition,
};
use crate::translation::{PromptVersion, StoredTranslation, Timestamp, UserEdit};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SourceError {
    #[error("file not found")]
    NotFound,
    #[error("unsupported or corrupt document")]
    Unreadable,
    #[error("document is password protected")]
    Encrypted,
    #[error("document password is wrong")]
    WrongPassword,
    #[error("section out of range")]
    SectionOutOfRange,
    #[error("extraction backend unavailable")]
    BackendUnavailable,
}

pub trait DocumentSource: Send + Sync {
    fn extractor_version(&self) -> u32;
    fn probe(
        &self,
        path: &Path,
        password: Option<&DocumentPassword>,
    ) -> Result<DocumentInfo, SourceError>;
    fn extract_section(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<Vec<ExtractedBlock>, SourceError>;
    fn is_scanned_section(
        &self,
        _path: &Path,
        _section: u32,
        _password: Option<&DocumentPassword>,
    ) -> bool {
        false
    }
}

pub trait PageRenderer: Send + Sync {
    fn render_section(
        &self,
        path: &Path,
        section: u32,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError>;

    fn page_size(
        &self,
        _path: &Path,
        _section: u32,
        _password: Option<&DocumentPassword>,
    ) -> Result<crate::ocr::PageSize, SourceError> {
        Err(SourceError::BackendUnavailable)
    }

    fn render_region(
        &self,
        _path: &Path,
        _section: u32,
        _region: Rect,
        _width_px: u32,
        _password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        Err(SourceError::BackendUnavailable)
    }

    fn embedded_image(
        &self,
        _path: &Path,
        _section: u32,
        _figure: u32,
        _width_px: u32,
    ) -> Result<RenderedPage, SourceError> {
        Err(SourceError::BackendUnavailable)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestKind {
    Paragraph,
    TableJson,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslateRequest {
    pub text: String,
    pub pair: LanguagePair,
    pub context: Option<String>,
    pub glossary: Vec<GlossaryTerm>,
    pub kind: RequestKind,
    pub instruction: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EngineError {
    #[error("engine unavailable")]
    Unavailable,
    #[error("engine timed out")]
    Timeout,
    #[error("engine rejected the request with status {status}")]
    Rejected { status: u16 },
    #[error("engine returned an invalid response")]
    InvalidResponse,
    #[error("engine endpoint is not allowed")]
    EndpointNotAllowed,
}

#[async_trait]
pub trait TranslationEngine: Send + Sync {
    fn descriptor(&self) -> &EngineDescriptor;
    fn prompt_version(&self) -> PromptVersion;
    async fn is_available(&self) -> bool;
    async fn translate(&self, request: &TranslateRequest) -> Result<String, EngineError>;
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum StoreError {
    #[error("record not found")]
    NotFound,
    #[error("storage failure")]
    Backend,
    #[error("stored data is corrupt")]
    Corrupt,
}

pub trait DocumentRepo: Send + Sync {
    fn upsert_document(&self, document: &NewDocument) -> Result<DocumentRecord, StoreError>;
    fn document(&self, id: DocumentId) -> Result<DocumentRecord, StoreError>;
    fn documents(&self) -> Result<Vec<DocumentRecord>, StoreError>;
    fn save_position(&self, id: DocumentId, section: u32, at: Timestamp) -> Result<(), StoreError>;
    fn set_source_lang(&self, id: DocumentId, lang: &LanguageCode) -> Result<(), StoreError>;
    fn mark_section(
        &self,
        id: DocumentId,
        section: u32,
        condition: SectionCondition,
    ) -> Result<(), StoreError>;
    fn section_conditions(
        &self,
        id: DocumentId,
    ) -> Result<Vec<(u32, SectionCondition)>, StoreError>;
    fn forget_section(&self, id: DocumentId, section: u32) -> Result<(), StoreError>;
    fn delete_document(&self, id: DocumentId) -> Result<(), StoreError>;
    fn section_blocks(
        &self,
        id: DocumentId,
        section: u32,
        extractor_version: u32,
    ) -> Result<Option<Vec<Block>>, StoreError>;
    fn save_section(
        &self,
        id: DocumentId,
        section: u32,
        extractor_version: u32,
        blocks: &[ExtractedBlock],
    ) -> Result<Vec<Block>, StoreError>;
}

pub trait TranslationRepo: Send + Sync {
    fn translations(
        &self,
        text_hash: &TextHash,
        pair: &LanguagePair,
    ) -> Result<Vec<StoredTranslation>, StoreError>;
    fn save_translation(&self, translation: &StoredTranslation) -> Result<(), StoreError>;
    fn user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
    ) -> Result<Option<UserEdit>, StoreError>;
    fn save_user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
        edit: &UserEdit,
    ) -> Result<(), StoreError>;
    fn delete_user_edit(
        &self,
        document_id: DocumentId,
        text_hash: &TextHash,
        target: &LanguageCode,
    ) -> Result<(), StoreError>;
    fn forget_translations(
        &self,
        document_id: DocumentId,
        target: &LanguageCode,
    ) -> Result<(), StoreError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GlossaryScope {
    Global,
    Document(DocumentId),
}

pub trait GlossaryRepo: Send + Sync {
    fn terms(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
    ) -> Result<Vec<GlossaryTerm>, StoreError>;
    fn save_term(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
        term: &GlossaryTerm,
    ) -> Result<(), StoreError>;
    fn delete_term(
        &self,
        scope: GlossaryScope,
        pair: &LanguagePair,
        source: &str,
    ) -> Result<(), StoreError>;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

pub trait EventSink: Send + Sync {
    fn emit(&self, event: DomainEvent);
}

pub type ProgressSink<'a> = &'a mut (dyn FnMut(crate::models::ModelProgress) + Send);

#[async_trait]
pub trait ModelStore: Send + Sync {
    fn catalog(&self) -> Vec<crate::models::CatalogEntry>;
    async fn installed(&self) -> Vec<crate::models::ModelId>;
    async fn downloaded_bytes(&self, id: &crate::models::ModelId) -> u64;
    async fn download(
        &self,
        id: &crate::models::ModelId,
        cancel: &crate::models::Cancellation,
        progress: ProgressSink<'_>,
    ) -> Result<(), crate::models::ModelStoreError>;
    async fn remove(
        &self,
        id: &crate::models::ModelId,
    ) -> Result<(), crate::models::DownloadFailure>;
    async fn location(&self, id: &crate::models::ModelId) -> Option<crate::models::ModelLocation>;
}

pub trait HardwareProbe: Send + Sync {
    fn profile(&self) -> crate::hardware::HardwareProfile;
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExportError {
    #[error("export file could not be written")]
    Write,
    #[error("image is not a valid PNG")]
    InvalidImage,
    #[error("export could not be packaged")]
    Package,
    #[error("export could not be typeset")]
    Typeset,
}

pub trait Exporter: Send + Sync {
    fn export(
        &self,
        book: &crate::book::BookIr,
        format: crate::book::ExportFormat,
        layout: crate::book::ExportLayout,
        output: &Path,
    ) -> Result<(), ExportError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockTranslation {
    pub section: u32,
    pub order: u32,
    pub text: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WriteError {
    #[error("format cannot be written")]
    Unsupported,
    #[error("source document cannot be read: {0}")]
    Source(#[from] SourceError),
    #[error("block {order} of section {section} does not exist")]
    UnknownBlock { section: u32, order: u32 },
    #[error("translation does not fit block {order} of section {section}")]
    InvalidTranslation { section: u32, order: u32 },
    #[error("translated copy could not be written")]
    Output,
}

pub trait DocumentWriter: Send + Sync {
    fn can_write(&self, path: &Path) -> bool;
    fn write_translated(
        &self,
        source: &Path,
        output: &Path,
        target: &LanguageCode,
        translations: &[BlockTranslation],
    ) -> Result<(), WriteError>;
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum OcrError {
    #[error("ocr models are not installed")]
    ModelsMissing,
    #[error("page image could not be decoded")]
    InvalidImage,
    #[error("text recognition failed")]
    Recognition,
}

pub trait OcrEngine: Send + Sync {
    fn kind(&self) -> crate::ocr::OcrEngineKind;
    fn is_available(&self) -> bool;
    fn recognize(
        &self,
        page: &RenderedPage,
        language: Option<&LanguageCode>,
    ) -> Result<crate::ocr::OcrPage, OcrError>;
}

pub trait NoteRepo: Send + Sync {
    fn notes(
        &self,
        document_id: crate::library::DocumentId,
    ) -> Result<Vec<crate::notes::Note>, StoreError>;
    fn save_note(&self, note: &crate::notes::NewNote) -> Result<crate::notes::Note, StoreError>;
    fn update_note(
        &self,
        id: crate::notes::NoteId,
        text: &str,
        color: Option<crate::notes::HighlightColor>,
        at: Timestamp,
    ) -> Result<crate::notes::Note, StoreError>;
    fn delete_note(&self, id: crate::notes::NoteId) -> Result<(), StoreError>;
}

pub trait SearchIndex: Send + Sync {
    fn candidates(
        &self,
        scope: crate::search::SearchScope,
        query: &crate::search::SearchQuery,
        limit: u32,
    ) -> Result<Vec<crate::search::SearchCandidate>, StoreError>;
    fn coverage(
        &self,
        scope: crate::search::SearchScope,
        extractor_version: u32,
    ) -> Result<crate::search::SearchCoverage, StoreError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BackgroundStatus {
    Running,
    Paused,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BackgroundRequest {
    pub document_id: crate::library::DocumentId,
    pub status: BackgroundStatus,
    pub requested_at: Timestamp,
}

pub trait BackgroundRepo: Send + Sync {
    fn background_requests(&self) -> Result<Vec<BackgroundRequest>, StoreError>;
    fn save_background_request(&self, request: &BackgroundRequest) -> Result<(), StoreError>;
}
