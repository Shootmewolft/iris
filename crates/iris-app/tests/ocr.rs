#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use iris_app::ocr::OcrSource;
use iris_domain::document::{BlockKind, Rect};
use iris_domain::language::LanguageCode;
use iris_domain::library::RenderedPage;
use iris_domain::ocr::{OcrEngineKind, OcrLine, OcrPage, OcrWord, PixelRect};
use iris_domain::ports::{DocumentSource, OcrEngine, OcrError, SourceError};
use support::{FAKE_PAGE_SIZE, FakeSource, figure, paragraph};

const SCANNED_TEXT: &str = "Recognized words from the scanned page";

struct FakeOcr {
    kind: OcrEngineKind,
    available: AtomicBool,
    calls: AtomicUsize,
    widths: std::sync::Mutex<Vec<u32>>,
    languages: std::sync::Mutex<Vec<Option<LanguageCode>>>,
}

impl FakeOcr {
    fn new(available: bool) -> Self {
        Self::of_kind(OcrEngineKind::Ocrs, available)
    }

    fn of_kind(kind: OcrEngineKind, available: bool) -> Self {
        Self {
            kind,
            available: AtomicBool::new(available),
            calls: AtomicUsize::new(0),
            widths: std::sync::Mutex::new(Vec::new()),
            languages: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl OcrEngine for FakeOcr {
    fn kind(&self) -> OcrEngineKind {
        self.kind
    }

    fn is_available(&self) -> bool {
        self.available.load(Ordering::SeqCst)
    }

    fn recognize(
        &self,
        page: &RenderedPage,
        language: Option<&LanguageCode>,
    ) -> Result<OcrPage, OcrError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.languages.lock().unwrap().push(language.cloned());
        self.widths.lock().unwrap().push(page.width_px);
        let mut x = 100.0;
        let words = SCANNED_TEXT
            .split(' ')
            .map(|text| {
                let word = OcrWord {
                    text: text.to_owned(),
                    bounds: PixelRect {
                        x,
                        y: 200.0,
                        width: 80.0,
                        height: 30.0,
                    },
                    confidence: 0.9,
                };
                x += 90.0;
                word
            })
            .collect();
        Ok(OcrPage {
            image: iris_domain::ocr::ImageSize {
                width_px: page.width_px,
                height_px: page.height_px,
            },
            lines: vec![OcrLine { words }],
        })
    }
}

fn full_page_scan() -> Vec<iris_domain::library::ExtractedBlock> {
    vec![figure(Some(Rect {
        x: 0.0,
        y: 0.0,
        width: FAKE_PAGE_SIZE.width_pt,
        height: FAKE_PAGE_SIZE.height_pt,
    }))]
}

fn ocr_source(
    pages: Vec<Vec<iris_domain::library::ExtractedBlock>>,
    ocr: Arc<FakeOcr>,
) -> OcrSource {
    let source = Arc::new(FakeSource::new(pages));
    OcrSource::new(source.clone(), source, ocr, PRINT_DPI)
}

const PRINT_DPI: u32 = 200;

#[test]
fn scanned_pages_are_read_with_ocr_at_print_resolution() {
    let ocr = Arc::new(FakeOcr::new(true));
    let source = ocr_source(vec![full_page_scan()], ocr.clone());

    let blocks = source
        .extract_section(Path::new("scan.pdf"), 0, None)
        .unwrap();

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].kind, BlockKind::Paragraph);
    assert_eq!(blocks[0].text, SCANNED_TEXT);
    assert_eq!(ocr.calls.load(Ordering::SeqCst), 1);
    assert_eq!(*ocr.widths.lock().unwrap(), vec![1700]);
}

#[test]
fn tells_scanned_pages_from_pages_with_a_text_layer() {
    let ocr = Arc::new(FakeOcr::new(true));
    let text = "A page that already has plenty of selectable text in it.";
    let source = ocr_source(vec![full_page_scan(), vec![paragraph(text)]], ocr.clone());

    assert!(source.is_scanned_section(Path::new("book.pdf"), 0, None));
    assert!(!source.is_scanned_section(Path::new("book.pdf"), 1, None));
    assert_eq!(ocr.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_page_whose_text_cannot_be_read_is_recognized_with_ocr() {
    let ocr = Arc::new(FakeOcr::new(true));
    let source = OcrSource::new(
        Arc::new(FakeSource::new(vec![vec![]]).damaging(0)),
        Arc::new(FakeSource::new(vec![vec![]])),
        ocr.clone(),
        PRINT_DPI,
    );

    let blocks = source
        .extract_section(Path::new("damaged.pdf"), 0, None)
        .unwrap();

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].text, SCANNED_TEXT);
}

#[test]
fn a_page_whose_text_cannot_be_read_stays_unreadable_without_ocr_models() {
    let ocr = Arc::new(FakeOcr::new(false));
    let source = OcrSource::new(
        Arc::new(FakeSource::new(vec![vec![]]).damaging(0)),
        Arc::new(FakeSource::new(vec![vec![]])),
        ocr,
        PRINT_DPI,
    );

    assert_eq!(
        source.extract_section(Path::new("damaged.pdf"), 0, None),
        Err(SourceError::Unreadable)
    );
}

#[test]
fn pages_with_a_text_layer_skip_ocr() {
    let ocr = Arc::new(FakeOcr::new(true));
    let text = "A page that already has plenty of selectable text in it.";
    let source = ocr_source(vec![vec![paragraph(text)]], ocr.clone());

    let blocks = source
        .extract_section(Path::new("book.pdf"), 0, None)
        .unwrap();

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].text, text);
    assert_eq!(ocr.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn without_ocr_models_scanned_pages_keep_their_extraction() {
    let ocr = Arc::new(FakeOcr::new(false));
    let source = ocr_source(vec![full_page_scan()], ocr.clone());

    let blocks = source
        .extract_section(Path::new("scan.pdf"), 0, None)
        .unwrap();

    assert_eq!(blocks, full_page_scan());
    assert_eq!(ocr.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn installing_ocr_models_changes_the_extractor_version() {
    let ocr = Arc::new(FakeOcr::new(false));
    let source = ocr_source(vec![full_page_scan()], ocr.clone());
    let before = source.extractor_version();

    ocr.available.store(true, Ordering::SeqCst);

    assert_ne!(source.extractor_version(), before);
}

#[test]
fn the_configured_resolution_sets_the_render_width() {
    let ocr = Arc::new(FakeOcr::new(true));
    let source = ocr_source(vec![full_page_scan(), full_page_scan()], ocr.clone());

    source.set_dpi(150);
    source
        .extract_section(Path::new("scan.pdf"), 0, None)
        .unwrap();
    source.set_dpi(300);
    source
        .extract_section(Path::new("scan.pdf"), 1, None)
        .unwrap();

    assert_eq!(*ocr.widths.lock().unwrap(), vec![1275, 2550]);
}

#[test]
fn recognized_paragraphs_carry_their_ocr_confidence() {
    let ocr = Arc::new(FakeOcr::new(true));
    let source = ocr_source(vec![full_page_scan()], ocr);

    let blocks = source
        .extract_section(Path::new("scan.pdf"), 0, None)
        .unwrap();

    let confidence = blocks[0].ocr_confidence.unwrap();
    assert!((confidence - 0.9).abs() < 1e-5, "confidence {confidence}");
}

#[test]
fn text_layer_paragraphs_have_no_ocr_confidence() {
    let ocr = Arc::new(FakeOcr::new(true));
    let text = "A page that already has plenty of selectable text in it.";
    let source = ocr_source(vec![vec![paragraph(text)]], ocr);

    let blocks = source
        .extract_section(Path::new("book.pdf"), 0, None)
        .unwrap();

    assert_eq!(blocks[0].ocr_confidence, None);
}

#[test]
fn switching_the_engine_reads_later_pages_with_the_new_engine() {
    let first = Arc::new(FakeOcr::new(true));
    let second = Arc::new(FakeOcr::new(true));
    let source = ocr_source(vec![full_page_scan(), full_page_scan()], first.clone());

    source
        .extract_section(Path::new("scan.pdf"), 0, None)
        .unwrap();
    source.set_engine(second.clone());
    source
        .extract_section(Path::new("scan.pdf"), 1, None)
        .unwrap();

    assert_eq!(first.calls.load(Ordering::SeqCst), 1);
    assert_eq!(second.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn switching_to_an_available_engine_changes_the_extractor_version() {
    let missing = Arc::new(FakeOcr::new(false));
    let installed = Arc::new(FakeOcr::new(true));
    let source = ocr_source(vec![full_page_scan()], missing);
    let before = source.extractor_version();

    source.set_engine(installed);

    assert_ne!(source.extractor_version(), before);
}

#[test]
fn switching_between_available_engines_changes_the_extractor_version() {
    let ocrs = Arc::new(FakeOcr::of_kind(OcrEngineKind::Ocrs, true));
    let tesseract = Arc::new(FakeOcr::of_kind(OcrEngineKind::Tesseract, true));
    let source = ocr_source(vec![full_page_scan()], ocrs);
    let before = source.extractor_version();

    source.set_engine(tesseract);

    assert_ne!(source.extractor_version(), before);
}

#[test]
fn scanned_pages_are_recognized_in_the_configured_source_language() {
    let engine = Arc::new(FakeOcr::new(true));
    let source = ocr_source(vec![full_page_scan(), full_page_scan()], engine.clone());
    let spanish = LanguageCode::parse("es").unwrap();

    source
        .extract_section(Path::new("scan.pdf"), 0, None)
        .unwrap();
    source.set_language(Some(spanish.clone()));
    source
        .extract_section(Path::new("scan.pdf"), 1, None)
        .unwrap();

    assert_eq!(*engine.languages.lock().unwrap(), vec![None, Some(spanish)]);
}
