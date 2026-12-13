use std::path::Path;

use iris_domain::language::LanguageCode;
use iris_domain::ports::{BlockTranslation, DocumentWriter, WriteError};

use crate::docx::write_docx;
use crate::epub::write_epub;
use crate::kind::FormatKind;
use crate::source::load;

#[derive(Debug, Default, Clone, Copy)]
pub struct FormatWriter;

impl FormatWriter {
    pub fn new() -> Self {
        Self
    }
}

impl DocumentWriter for FormatWriter {
    fn can_write(&self, path: &Path) -> bool {
        FormatKind::from_path(path).is_some_and(FormatKind::round_trips)
    }

    fn write_translated(
        &self,
        source: &Path,
        output: &Path,
        target: &LanguageCode,
        translations: &[BlockTranslation],
    ) -> Result<(), WriteError> {
        if !self.can_write(source) {
            return Err(WriteError::Unsupported);
        }
        let (kind, bytes) = load(source)?;
        let written = match kind {
            FormatKind::Docx => write_docx(bytes, target, translations)?,
            FormatKind::Epub => write_epub(bytes, target, translations)?,
            _ => return Err(WriteError::Unsupported),
        };
        std::fs::write(output, written).map_err(|_| WriteError::Output)
    }
}
