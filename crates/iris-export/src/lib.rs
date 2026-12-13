mod content;
pub mod epub;
pub mod html;
pub mod markdown;
mod markup;
pub mod pdf;

use std::path::Path;
use std::sync::Arc;

use iris_domain::book::{BookIr, ExportFormat, ExportLayout};
use iris_domain::ports::{Clock, ExportError, Exporter};

pub struct FileExporter {
    clock: Arc<dyn Clock>,
}

impl FileExporter {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self { clock }
    }

    pub fn render(
        &self,
        book: &BookIr,
        format: ExportFormat,
        layout: ExportLayout,
    ) -> Result<Vec<u8>, ExportError> {
        match format {
            ExportFormat::Markdown => markdown::render(book, layout).map(String::into_bytes),
            ExportFormat::Html => html::render(book, layout).map(String::into_bytes),
            ExportFormat::Epub => epub::render(book, layout, self.clock.now()),
            ExportFormat::Pdf => pdf::render(book, layout),
        }
    }
}

impl Exporter for FileExporter {
    fn export(
        &self,
        book: &BookIr,
        format: ExportFormat,
        layout: ExportLayout,
        output: &Path,
    ) -> Result<(), ExportError> {
        let bytes = self.render(book, format, layout)?;
        std::fs::write(output, bytes).map_err(|_| ExportError::Write)
    }
}
