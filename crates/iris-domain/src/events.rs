use crate::engine::EngineId;
use crate::library::{BlockId, DocumentId, ImportStage};
use crate::translation::{Display, Provenance};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureReason {
    EngineUnavailable,
    Timeout,
    InvalidOutput,
    Rejected,
    Storage,
}

impl FailureReason {
    pub fn is_transient(self) -> bool {
        matches!(self, Self::EngineUnavailable | Self::Timeout)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainEvent {
    BlockQueued {
        document_id: DocumentId,
        block_id: BlockId,
    },
    BlockTranslating {
        document_id: DocumentId,
        block_id: BlockId,
        engine: EngineId,
    },
    BlockTranslated {
        document_id: DocumentId,
        block_id: BlockId,
        display: Display,
        provenance: Option<Provenance>,
    },
    BlockFailed {
        document_id: DocumentId,
        block_id: BlockId,
        reason: FailureReason,
    },
    EngineSwitched {
        from: EngineId,
        to: EngineId,
    },
    ModelDownloadProgress {
        model: crate::models::ModelId,
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    ModelInstalled {
        model: crate::models::ModelId,
    },
    ModelDownloadFailed {
        model: crate::models::ModelId,
        reason: crate::models::DownloadFailure,
    },
    ModelDownloadCancelled {
        model: crate::models::ModelId,
    },
    DocumentImport {
        document_id: DocumentId,
        stage: ImportStage,
    },
    BackgroundProgress {
        document_id: DocumentId,
        status: crate::ports::BackgroundStatus,
        translated: u32,
        total: u32,
    },
}
