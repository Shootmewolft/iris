use std::path::Path;
use std::sync::Arc;

use iris_domain::document::Rect;
use iris_domain::library::{DocumentInfo, DocumentPassword, ExtractedBlock, RenderedPage};
use iris_domain::ocr::PageSize;
use iris_domain::ports::{DocumentSource, PageRenderer, SourceError};

const PDF_EXTENSION: &str = "pdf";
const VERSION_SPAN: u32 = 1000;

pub struct RoutingSource<P, F> {
    pdf: Arc<P>,
    formats: Arc<F>,
    format_extensions: &'static [&'static str],
}

enum Route<'a, P, F> {
    Pdf(&'a P),
    Format(&'a F),
}

impl<P, F> RoutingSource<P, F> {
    pub fn new(pdf: Arc<P>, formats: Arc<F>, format_extensions: &'static [&'static str]) -> Self {
        Self {
            pdf,
            formats,
            format_extensions,
        }
    }

    fn route(&self, path: &Path) -> Result<Route<'_, P, F>, SourceError> {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if extension == PDF_EXTENSION {
            Ok(Route::Pdf(&self.pdf))
        } else if self.format_extensions.contains(&extension.as_str()) {
            Ok(Route::Format(&self.formats))
        } else {
            Err(SourceError::Unreadable)
        }
    }
}

impl<P: DocumentSource, F: DocumentSource> DocumentSource for RoutingSource<P, F> {
    fn extractor_version(&self) -> u32 {
        self.pdf.extractor_version() * VERSION_SPAN + self.formats.extractor_version()
    }

    fn probe(
        &self,
        path: &Path,
        password: Option<&DocumentPassword>,
    ) -> Result<DocumentInfo, SourceError> {
        match self.route(path)? {
            Route::Pdf(source) => source.probe(path, password),
            Route::Format(source) => source.probe(path, password),
        }
    }

    fn extract_section(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<Vec<ExtractedBlock>, SourceError> {
        match self.route(path)? {
            Route::Pdf(source) => source.extract_section(path, section, password),
            Route::Format(source) => source.extract_section(path, section, password),
        }
    }
}

impl<P: PageRenderer, F: PageRenderer> PageRenderer for RoutingSource<P, F> {
    fn render_section(
        &self,
        path: &Path,
        section: u32,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        match self.route(path)? {
            Route::Pdf(renderer) => renderer.render_section(path, section, width_px, password),
            Route::Format(_) => Err(SourceError::BackendUnavailable),
        }
    }

    fn page_size(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<PageSize, SourceError> {
        match self.route(path)? {
            Route::Pdf(renderer) => renderer.page_size(path, section, password),
            Route::Format(_) => Err(SourceError::BackendUnavailable),
        }
    }

    fn render_region(
        &self,
        path: &Path,
        section: u32,
        region: Rect,
        width_px: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<RenderedPage, SourceError> {
        match self.route(path)? {
            Route::Pdf(renderer) => {
                renderer.render_region(path, section, region, width_px, password)
            }
            Route::Format(_) => Err(SourceError::BackendUnavailable),
        }
    }

    fn embedded_image(
        &self,
        path: &Path,
        section: u32,
        figure: u32,
        width_px: u32,
    ) -> Result<RenderedPage, SourceError> {
        match self.route(path)? {
            Route::Pdf(_) => Err(SourceError::BackendUnavailable),
            Route::Format(renderer) => renderer.embedded_image(path, section, figure, width_px),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use iris_domain::document::{BlockKind, ContentHash};
    use iris_domain::library::{DocumentFormat, SectionKind};

    use super::*;

    const FORMAT_EXTENSIONS: &[&str] = &["docx", "epub"];
    const PDF_VERSION: u32 = 2;
    const FORMATS_VERSION: u32 = 1;

    struct Fake {
        format: DocumentFormat,
        version: u32,
    }

    impl DocumentSource for Fake {
        fn extractor_version(&self) -> u32 {
            self.version
        }

        fn probe(
            &self,
            _path: &Path,
            _password: Option<&DocumentPassword>,
        ) -> Result<DocumentInfo, SourceError> {
            Ok(DocumentInfo {
                content_hash: ContentHash::from_bytes([0; 32]),
                format: self.format,
                title: None,
                section_kind: SectionKind::Page,
                section_count: 1,
            })
        }

        fn extract_section(
            &self,
            _path: &Path,
            _section: u32,
            _password: Option<&DocumentPassword>,
        ) -> Result<Vec<ExtractedBlock>, SourceError> {
            Ok(vec![ExtractedBlock {
                kind: BlockKind::Paragraph,
                text: format!("{:?}", self.format),
                rect: None,
                ocr_confidence: None,
            }])
        }
    }

    impl PageRenderer for Fake {
        fn render_section(
            &self,
            _path: &Path,
            _section: u32,
            width_px: u32,
            _password: Option<&DocumentPassword>,
        ) -> Result<RenderedPage, SourceError> {
            Ok(RenderedPage {
                png: Vec::new(),
                width_px,
                height_px: width_px,
            })
        }
    }

    fn routing() -> RoutingSource<Fake, Fake> {
        RoutingSource::new(
            Arc::new(Fake {
                format: DocumentFormat::Pdf,
                version: PDF_VERSION,
            }),
            Arc::new(Fake {
                format: DocumentFormat::Docx,
                version: FORMATS_VERSION,
            }),
            FORMAT_EXTENSIONS,
        )
    }

    #[test]
    fn pdf_files_go_to_pdfium_and_others_to_the_format_readers() {
        let source = routing();
        let pdf = source.probe(&PathBuf::from("/b/Book.PDF"), None).unwrap();
        let docx = source.probe(&PathBuf::from("/b/notes.docx"), None).unwrap();
        assert_eq!(pdf.format, DocumentFormat::Pdf);
        assert_eq!(docx.format, DocumentFormat::Docx);
    }

    #[test]
    fn unknown_extensions_are_unreadable() {
        assert_eq!(
            routing().probe(&PathBuf::from("/b/slides.pptx"), None),
            Err(SourceError::Unreadable)
        );
    }

    #[test]
    fn only_pdf_pages_can_be_rendered() {
        let source = routing();
        assert!(
            source
                .render_section(&PathBuf::from("/b/a.pdf"), 0, 300, None)
                .is_ok()
        );
        assert_eq!(
            source.render_section(&PathBuf::from("/b/a.epub"), 0, 300, None),
            Err(SourceError::BackendUnavailable)
        );
    }

    #[test]
    fn a_change_in_either_extractor_changes_the_combined_version() {
        assert_eq!(
            routing().extractor_version(),
            PDF_VERSION * VERSION_SPAN + FORMATS_VERSION
        );
    }
}
