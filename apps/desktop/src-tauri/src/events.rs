use iris_domain::events::DomainEvent;
use iris_domain::ports::EventSink;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;
use tauri_specta::Event;

use crate::dto::{DisplayDto, EngineStatusDto, FailureDto, ProvenanceDto, SettingsDto};
use crate::dto_library::ImportStageDto;
use crate::dto_models::DownloadFailureDto;
use crate::dto_notes::BackgroundStatusDto;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct TranslationQueued {
    pub document_id: i64,
    pub block_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct TranslationStarted {
    pub document_id: i64,
    pub block_id: i64,
}

#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct TranslationDone {
    pub document_id: i64,
    pub block_id: i64,
    pub display: DisplayDto,
    pub provenance: Option<ProvenanceDto>,
}

#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct TranslationFailed {
    pub document_id: i64,
    pub block_id: i64,
    pub failure: FailureDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct EngineFallback {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatusChanged {
    pub status: EngineStatusDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct ModelDownloadProgressed {
    pub model_id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct ModelInstalled {
    pub model_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct ModelDownloadFailed {
    pub model_id: String,
    pub reason: DownloadFailureDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct ModelDownloadCancelled {
    pub model_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundTranslationProgressed {
    pub document_id: i64,
    pub status: BackgroundStatusDto,
    pub translated: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct DocumentImportProgressed {
    pub document_id: i64,
    pub stage: ImportStageDto,
}

pub struct TauriEventSink {
    pub app: AppHandle,
}

impl EventSink for TauriEventSink {
    fn emit(&self, event: DomainEvent) {
        let app = &self.app;
        let _ = match event {
            DomainEvent::BlockQueued {
                document_id,
                block_id,
            } => TranslationQueued {
                document_id: document_id.0,
                block_id: block_id.0,
            }
            .emit(app),
            DomainEvent::BlockTranslating {
                document_id,
                block_id,
                ..
            } => TranslationStarted {
                document_id: document_id.0,
                block_id: block_id.0,
            }
            .emit(app),
            DomainEvent::BlockTranslated {
                document_id,
                block_id,
                display,
                provenance,
            } => TranslationDone {
                document_id: document_id.0,
                block_id: block_id.0,
                display: (&display).into(),
                provenance: provenance.as_ref().map(Into::into),
            }
            .emit(app),
            DomainEvent::BlockFailed {
                document_id,
                block_id,
                reason,
            } => TranslationFailed {
                document_id: document_id.0,
                block_id: block_id.0,
                failure: reason.into(),
            }
            .emit(app),
            DomainEvent::EngineSwitched { from, to } => EngineFallback {
                from: from.as_str().to_owned(),
                to: to.as_str().to_owned(),
            }
            .emit(app),
            DomainEvent::ModelDownloadProgress {
                model,
                downloaded_bytes,
                total_bytes,
            } => ModelDownloadProgressed {
                model_id: model.as_str().to_owned(),
                downloaded_bytes,
                total_bytes,
            }
            .emit(app),
            DomainEvent::ModelInstalled { model } => ModelInstalled {
                model_id: model.as_str().to_owned(),
            }
            .emit(app),
            DomainEvent::ModelDownloadFailed { model, reason } => ModelDownloadFailed {
                model_id: model.as_str().to_owned(),
                reason: reason.into(),
            }
            .emit(app),
            DomainEvent::ModelDownloadCancelled { model } => ModelDownloadCancelled {
                model_id: model.as_str().to_owned(),
            }
            .emit(app),
            DomainEvent::DocumentImport { document_id, stage } => DocumentImportProgressed {
                document_id: document_id.0,
                stage: stage.into(),
            }
            .emit(app),
            DomainEvent::BackgroundProgress {
                document_id,
                status,
                translated,
                total,
            } => BackgroundTranslationProgressed {
                document_id: document_id.0,
                status: status.into(),
                translated,
                total,
            }
            .emit(app),
        };
    }
}

#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct SettingsChanged(pub SettingsDto);

#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct ConfigFileChanged;
