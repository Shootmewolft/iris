use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

use iris_domain::language::LanguageCode;
use iris_domain::library::{DocumentInfo, DocumentPassword, ExtractedBlock, clamp_render_width};
use iris_domain::ocr::{ImageSize, OcrEngineKind, is_scanned_page, ocr_blocks};
use iris_domain::ports::{DocumentSource, OcrEngine, PageRenderer, SourceError};

const POINTS_PER_INCH: f32 = 72.0;

pub struct OcrSource {
    source: Arc<dyn DocumentSource>,
    renderer: Arc<dyn PageRenderer>,
    ocr: RwLock<Arc<dyn OcrEngine>>,
    dpi: AtomicU32,
    language: RwLock<Option<LanguageCode>>,
}

impl OcrSource {
    pub fn new(
        source: Arc<dyn DocumentSource>,
        renderer: Arc<dyn PageRenderer>,
        ocr: Arc<dyn OcrEngine>,
        dpi: u32,
    ) -> Self {
        Self {
            source,
            renderer,
            ocr: RwLock::new(ocr),
            dpi: AtomicU32::new(dpi),
            language: RwLock::new(None),
        }
    }

    pub fn set_dpi(&self, dpi: u32) {
        self.dpi.store(dpi, Ordering::Relaxed);
    }

    pub fn set_engine(&self, engine: Arc<dyn OcrEngine>) {
        *self.ocr.write().unwrap_or_else(PoisonError::into_inner) = engine;
    }

    pub fn set_language(&self, language: Option<LanguageCode>) {
        *self
            .language
            .write()
            .unwrap_or_else(PoisonError::into_inner) = language;
    }

    fn language(&self) -> Option<LanguageCode> {
        self.language
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn engine(&self) -> Arc<dyn OcrEngine> {
        Arc::clone(&self.ocr.read().unwrap_or_else(PoisonError::into_inner))
    }

    fn recognized(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
        extracted: &[ExtractedBlock],
    ) -> Option<Vec<ExtractedBlock>> {
        let ocr = self.engine();
        if !ocr.is_available() {
            return None;
        }
        let size = self.renderer.page_size(path, section, password).ok()?;
        if !is_scanned_page(extracted, size) {
            return None;
        }
        let dpi = self.dpi.load(Ordering::Relaxed) as f32;
        let width_px = clamp_render_width((size.width_pt / POINTS_PER_INCH * dpi).round() as u32);
        let page = self
            .renderer
            .render_section(path, section, width_px, password)
            .ok()?;
        let recognized = ocr.recognize(&page, self.language().as_ref()).ok()?;
        let image = ImageSize {
            width_px: page.width_px,
            height_px: page.height_px,
        };
        let blocks = ocr_blocks(&recognized.lines, size, image);
        (!blocks.is_empty()).then_some(blocks)
    }
}

impl DocumentSource for OcrSource {
    fn extractor_version(&self) -> u32 {
        let engine = self.engine();
        let slot = if engine.is_available() {
            engine.kind().slot()
        } else {
            0
        };
        self.source.extractor_version() * OcrEngineKind::slots() + slot
    }

    fn probe(
        &self,
        path: &Path,
        password: Option<&DocumentPassword>,
    ) -> Result<DocumentInfo, SourceError> {
        self.source.probe(path, password)
    }

    fn is_scanned_section(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> bool {
        let Ok(extracted) = self.source.extract_section(path, section, password) else {
            return false;
        };
        self.renderer
            .page_size(path, section, password)
            .is_ok_and(|size| is_scanned_page(&extracted, size))
    }

    fn extract_section(
        &self,
        path: &Path,
        section: u32,
        password: Option<&DocumentPassword>,
    ) -> Result<Vec<ExtractedBlock>, SourceError> {
        let extracted = match self.source.extract_section(path, section, password) {
            Err(SourceError::Unreadable) => {
                return self
                    .recognized(path, section, password, &[])
                    .ok_or(SourceError::Unreadable);
            }
            other => other?,
        };
        Ok(self
            .recognized(path, section, password, &extracted)
            .unwrap_or(extracted))
    }
}
