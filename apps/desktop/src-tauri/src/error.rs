use iris_app::AppError;
use iris_app::export::ExportDocumentError;
use iris_app::models::ModelError;
use iris_app::notes::NotesError;
use iris_app::study::StudyError;
use iris_config::ConfigError;
use iris_domain::events::FailureReason;
use iris_domain::ports::{EngineError, SourceError, StoreError, WriteError};
use iris_engines::sidecar::SidecarError;
use iris_store::backup::BackupError;
use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    FileNotFound,
    UnreadableDocument,
    EncryptedDocument,
    WrongPassword,
    SectionOutOfRange,
    BlockNotFound,
    EmptyEdit,
    Storage,
    InvalidConfig,
    InvalidLanguage,
    EngineNotAllowed,
    EngineUnreachable,
    EngineMissingModel,
    SidecarUnavailable,
    SidecarFailed,
    Internal,
    UnknownModel,
    ModelBusy,
    ModelStorage,
    BlankGlossaryTerm,
    RetranslationFailed,
    NotABackup,
    BackupFromNewerVersion,
    BackupFailed,
    ExportFailed,
    ExportUnsupported,
    EmptyNote,
    InvalidSelection,
    NoteNotFound,
    BasicUnavailable,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: ErrorCode,
}

impl From<ErrorCode> for CommandError {
    fn from(code: ErrorCode) -> Self {
        Self { code }
    }
}

impl From<SourceError> for CommandError {
    fn from(error: SourceError) -> Self {
        match error {
            SourceError::NotFound => ErrorCode::FileNotFound,
            SourceError::Unreadable => ErrorCode::UnreadableDocument,
            SourceError::Encrypted => ErrorCode::EncryptedDocument,
            SourceError::WrongPassword => ErrorCode::WrongPassword,
            SourceError::SectionOutOfRange => ErrorCode::SectionOutOfRange,
            SourceError::BackendUnavailable => ErrorCode::Internal,
        }
        .into()
    }
}

impl From<BackupError> for CommandError {
    fn from(error: BackupError) -> Self {
        match error {
            BackupError::NotABackup => ErrorCode::NotABackup,
            BackupError::FromNewerVersion => ErrorCode::BackupFromNewerVersion,
            BackupError::Io | BackupError::Store => ErrorCode::BackupFailed,
        }
        .into()
    }
}

impl From<StoreError> for CommandError {
    fn from(_: StoreError) -> Self {
        ErrorCode::Storage.into()
    }
}

impl From<AppError> for CommandError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::Source(source) => source.into(),
            AppError::Store(store) => store.into(),
            AppError::SectionOutOfRange => ErrorCode::SectionOutOfRange.into(),
            AppError::BlockNotFound => ErrorCode::BlockNotFound.into(),
            AppError::EmptyEdit => ErrorCode::EmptyEdit.into(),
            AppError::TaskFailed => ErrorCode::Internal.into(),
            AppError::BasicUnavailable => ErrorCode::BasicUnavailable.into(),
        }
    }
}

impl From<ExportDocumentError> for CommandError {
    fn from(error: ExportDocumentError) -> Self {
        match error {
            ExportDocumentError::App(app) => app.into(),
            ExportDocumentError::Write(WriteError::Unsupported) => {
                ErrorCode::ExportUnsupported.into()
            }
            ExportDocumentError::Write(WriteError::Source(source)) => source.into(),
            ExportDocumentError::Export(_) | ExportDocumentError::Write(_) => {
                ErrorCode::ExportFailed.into()
            }
        }
    }
}

impl From<StudyError> for CommandError {
    fn from(error: StudyError) -> Self {
        match error {
            StudyError::App(app) => app.into(),
            StudyError::BlankTerm => ErrorCode::BlankGlossaryTerm.into(),
            StudyError::Retranslation(reason) => match reason {
                FailureReason::EngineUnavailable | FailureReason::Timeout => {
                    ErrorCode::EngineUnreachable
                }
                FailureReason::InvalidOutput | FailureReason::Rejected => {
                    ErrorCode::RetranslationFailed
                }
                FailureReason::Storage => ErrorCode::Storage,
            }
            .into(),
        }
    }
}

impl From<ConfigError> for CommandError {
    fn from(_: ConfigError) -> Self {
        ErrorCode::InvalidConfig.into()
    }
}

impl From<EngineError> for CommandError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::EndpointNotAllowed => ErrorCode::EngineNotAllowed,
            _ => ErrorCode::EngineUnreachable,
        }
        .into()
    }
}

impl From<SidecarError> for CommandError {
    fn from(error: SidecarError) -> Self {
        match error {
            SidecarError::Spawn => ErrorCode::SidecarUnavailable,
            _ => ErrorCode::SidecarFailed,
        }
        .into()
    }
}

impl From<ModelError> for CommandError {
    fn from(error: ModelError) -> Self {
        match error {
            ModelError::UnknownModel => ErrorCode::UnknownModel,
            ModelError::AlreadyDownloading | ModelError::Busy => ErrorCode::ModelBusy,
            ModelError::Failed(_) => ErrorCode::ModelStorage,
        }
        .into()
    }
}

impl From<NotesError> for CommandError {
    fn from(error: NotesError) -> Self {
        match error {
            NotesError::App(app) => app.into(),
            NotesError::EmptyNote => ErrorCode::EmptyNote.into(),
            NotesError::InvalidSelection => ErrorCode::InvalidSelection.into(),
            NotesError::NoteNotFound => ErrorCode::NoteNotFound.into(),
        }
    }
}

pub type CommandResult<T> = Result<T, CommandError>;
