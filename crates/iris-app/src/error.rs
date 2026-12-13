use iris_domain::ports::{SourceError, StoreError};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AppError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("section out of range")]
    SectionOutOfRange,
    #[error("block not found")]
    BlockNotFound,
    #[error("edit is empty")]
    EmptyEdit,
    #[error("background task failed")]
    TaskFailed,
    #[error("basic tier is not installed")]
    BasicUnavailable,
}
