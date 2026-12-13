#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use iris_domain::document::BlockKind;
use iris_domain::library::RenderedPage;
use iris_domain::ocr::{PageSize, ocr_blocks};
use iris_domain::ports::{OcrEngine, OcrError};
use iris_ocr::{DETECTION_MODEL_FILE, OcrsEngine, RECOGNITION_MODEL_FILE};

const MODELS_ENV: &str = "IRIS_OCR_MODELS";
const DEFAULT_MODELS_DIR: &str = ".local/share/iris-phase0/models/ocrs";
const PROSE_DOC: &str = "prose";
const FIRST_PAGE_PARAGRAPHS: [u64; 2] = [2, 3];
const SCANNED_PAGE_WIDTH_PX: u32 = 1100;
const SCANNED_PAGE_HEIGHT_PX: u32 = 1700;
const MIN_WORD_RECALL: f32 = 0.9;
const PROSE_PAGE_SIZE: PageSize = PageSize {
    width_pt: 396.0,
    height_pt: 612.0,
};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn scanned_page() -> RenderedPage {
    let png = std::fs::read(fixtures().join("scanned/prose-page.png")).unwrap();
    RenderedPage {
        png,
        width_px: SCANNED_PAGE_WIDTH_PX,
        height_px: SCANNED_PAGE_HEIGHT_PX,
    }
}

fn models_dir() -> PathBuf {
    std::env::var_os(MODELS_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("HOME is set")).join(DEFAULT_MODELS_DIR)
        })
}

fn normalized_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

fn expected_paragraphs() -> Vec<String> {
    std::fs::read_to_string(fixtures().join("phase0/paragraphs.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|unit| {
            unit["doc"] == PROSE_DOC
                && FIRST_PAGE_PARAGRAPHS.contains(&unit["seq"].as_u64().unwrap())
        })
        .map(|unit| unit["text"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn unavailable_without_model_files() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!OcrsEngine::new(dir.path()).is_available());
}

#[test]
fn unavailable_with_only_one_model_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(DETECTION_MODEL_FILE), b"model").unwrap();
    assert!(!OcrsEngine::new(dir.path()).is_available());
}

#[test]
fn available_when_both_model_files_exist() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(DETECTION_MODEL_FILE), b"model").unwrap();
    std::fs::write(dir.path().join(RECOGNITION_MODEL_FILE), b"model").unwrap();
    assert!(OcrsEngine::new(dir.path()).is_available());
}

#[test]
fn rejects_a_page_that_is_not_png() {
    let dir = tempfile::tempdir().unwrap();
    let page = RenderedPage {
        png: b"not a png".to_vec(),
        width_px: 1,
        height_px: 1,
    };
    assert_eq!(
        OcrsEngine::new(dir.path()).recognize(&page, None),
        Err(OcrError::InvalidImage)
    );
}

#[test]
fn reports_missing_models_for_a_valid_page() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        OcrsEngine::new(dir.path()).recognize(&scanned_page(), None),
        Err(OcrError::ModelsMissing)
    );
}

#[test]
fn reports_missing_models_when_files_are_corrupt() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(DETECTION_MODEL_FILE), b"model").unwrap();
    std::fs::write(dir.path().join(RECOGNITION_MODEL_FILE), b"model").unwrap();
    assert_eq!(
        OcrsEngine::new(dir.path()).recognize(&scanned_page(), None),
        Err(OcrError::ModelsMissing)
    );
}

#[test]
#[ignore = "needs the ocrs models in IRIS_OCR_MODELS or ~/.local/share/iris-phase0/models/ocrs"]
fn recognizes_the_scanned_prose_page() {
    let engine = OcrsEngine::new(models_dir());
    assert!(engine.is_available());

    let started = Instant::now();
    let recognized = engine.recognize(&scanned_page(), None).unwrap();
    println!("cold ocr took {:?}", started.elapsed());
    let started = Instant::now();
    assert_eq!(engine.recognize(&scanned_page(), None).unwrap(), recognized);
    println!("warm ocr took {:?}", started.elapsed());

    let found: HashSet<String> = normalized_words(&recognized.text()).into_iter().collect();
    for paragraph in expected_paragraphs() {
        let expected = normalized_words(&paragraph);
        let hits = expected.iter().filter(|word| found.contains(*word)).count();
        let recall = hits as f32 / expected.len() as f32;
        assert!(
            recall >= MIN_WORD_RECALL,
            "recall {recall} for {paragraph:?} in {:?}",
            recognized.text()
        );
    }

    let blocks = ocr_blocks(&recognized.lines, PROSE_PAGE_SIZE, recognized.image);
    for block in &blocks {
        println!("{:?} {:?} {}", block.kind, block.rect, block.text);
    }
    assert!(blocks.iter().any(|block| {
        block.kind == BlockKind::Paragraph
            && block
                .text
                .starts_with("Every evening at a quarter past six")
    }));
    assert!(blocks.iter().all(|block| block.rect.is_some_and(|rect| {
        rect.x >= 0.0
            && rect.y >= 0.0
            && rect.x + rect.width <= PROSE_PAGE_SIZE.width_pt
            && rect.y + rect.height <= PROSE_PAGE_SIZE.height_pt
    })));
}

#[test]
fn decodes_grayscale_with_alpha_before_loading_models() {
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 2, 2);
        encoder.set_color(png::ColorType::GrayscaleAlpha);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&[0, 255, 255, 255, 128, 255, 64, 0])
            .unwrap();
    }
    let page = RenderedPage {
        png,
        width_px: 2,
        height_px: 2,
    };
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        OcrsEngine::new(dir.path()).recognize(&page, None),
        Err(OcrError::ModelsMissing)
    );
}
