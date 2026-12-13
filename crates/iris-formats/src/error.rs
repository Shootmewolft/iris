use iris_domain::ports::{SourceError, WriteError};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum FormatError {
    #[error("file not found")]
    NotFound,
    #[error("file could not be read or written: {0}")]
    Io(std::io::Error),
    #[error("archive is invalid: {0}")]
    Archive(#[from] zip::result::ZipError),
    #[error("markup is invalid: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("markup attribute is invalid: {0}")]
    Attribute(#[from] quick_xml::events::attributes::AttrError),
    #[error("markup is not balanced")]
    Unbalanced,
    #[error("required part {0} is missing")]
    MissingPart(String),
    #[error("part {0} exceeds the size limit")]
    PartTooLarge(String),
    #[error("text is not valid UTF-8")]
    Encoding,
    #[error("format is not supported")]
    Unsupported,
    #[error("section out of range")]
    SectionOutOfRange,
}

impl From<std::io::Error> for FormatError {
    fn from(error: std::io::Error) -> Self {
        if error.kind() == std::io::ErrorKind::NotFound {
            FormatError::NotFound
        } else {
            FormatError::Io(error)
        }
    }
}

impl From<FormatError> for SourceError {
    fn from(error: FormatError) -> Self {
        match error {
            FormatError::NotFound => SourceError::NotFound,
            FormatError::SectionOutOfRange => SourceError::SectionOutOfRange,
            _ => SourceError::Unreadable,
        }
    }
}

impl From<FormatError> for WriteError {
    fn from(error: FormatError) -> Self {
        match error {
            FormatError::Unsupported => WriteError::Unsupported,
            other => WriteError::Source(SourceError::from(other)),
        }
    }
}
