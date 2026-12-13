#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::library::RenderedPage;
use iris_domain::ocr::{PageSize, ocr_blocks};
use iris_domain::ports::{OcrEngine, OcrError};
use iris_ocr::{
    TESSERACT_FALLBACK_LANGUAGE, TESSERACT_PROGRAM, TesseractEngine, parse_language_list,
    parse_tsv, tesseract_language,
};

const SCANNED_PAGE_WIDTH_PX: u32 = 1100;
const SCANNED_PAGE_HEIGHT_PX: u32 = 1700;
const PROSE_PAGE_SIZE: PageSize = PageSize {
    width_pt: 396.0,
    height_pt: 612.0,
};
const MISSING_PROGRAM: &str = "/nonexistent/iris/tesseract";

const SAMPLE_TSV: &str =
    "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext
1\t1\t0\t0\t0\t0\t0\t0\t1100\t1700\t-1\t
2\t1\t1\t0\t0\t0\t387\t60\t327\t26\t-1\t
3\t1\t1\t1\t0\t0\t387\t60\t327\t26\t-1\t
4\t1\t1\t1\t1\t0\t387\t60\t327\t26\t-1\t
5\t1\t1\t1\t1\t1\t387\t61\t42\t19\t91.5\tThe
5\t1\t1\t1\t1\t2\t440\t61\t81\t24\t80\tKeeper
4\t1\t1\t1\t2\t0\t387\t90\t200\t26\t-1\t
5\t1\t1\t1\t2\t1\t387\t90\t60\t20\t70\tof
5\t1\t1\t1\t2\t2\t460\t90\t10\t20\t-1\t
5\t1\t1\t1\t2\t3\t480\t90\t70\t20\t95\tLights
5\t1\t2\t1\t1\t1\t143\t159\t90\t30\t50\tEvery
";

const LIST_LANGS_OUTPUT: &str =
    "List of available languages in \"/usr/share/tessdata/\" (3):\neng\nosd\nspa\n";

fn code(raw: &str) -> LanguageCode {
    LanguageCode::parse(raw).unwrap()
}

fn installed(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn line_texts(tsv: &str) -> Vec<Vec<String>> {
    parse_tsv(tsv)
        .iter()
        .map(|line| line.words.iter().map(|word| word.text.clone()).collect())
        .collect()
}

#[test]
fn word_rows_are_grouped_into_lines_by_block_paragraph_and_line() {
    assert_eq!(
        line_texts(SAMPLE_TSV),
        vec![
            vec!["The".to_owned(), "Keeper".to_owned()],
            vec!["of".to_owned(), "Lights".to_owned()],
            vec!["Every".to_owned()],
        ]
    );
}

#[test]
fn word_confidence_is_a_fraction_and_bounds_are_pixels() {
    let lines = parse_tsv(SAMPLE_TSV);
    let first = &lines[0].words[0];
    assert!((first.confidence - 0.915).abs() < 1e-5);
    assert_eq!(first.bounds.x, 387.0);
    assert_eq!(first.bounds.y, 61.0);
    assert_eq!(first.bounds.width, 42.0);
    assert_eq!(first.bounds.height, 19.0);
    assert!((lines[0].words[1].confidence - 0.8).abs() < 1e-5);
}

#[test]
fn rows_without_a_confidence_are_skipped() {
    let lines = parse_tsv(SAMPLE_TSV);
    assert_eq!(lines[1].words.len(), 2);
    assert!(
        lines
            .iter()
            .flat_map(|line| &line.words)
            .all(|word| { (0.0..=1.0).contains(&word.confidence) && !word.text.is_empty() })
    );
}

#[test]
fn malformed_rows_and_a_header_alone_yield_no_lines() {
    assert!(parse_tsv("level\tpage_num\n5\tgarbage\n").is_empty());
    assert!(parse_tsv("").is_empty());
}

#[test]
fn language_list_skips_the_heading_line() {
    assert_eq!(
        parse_language_list(LIST_LANGS_OUTPUT),
        installed(&["eng", "osd", "spa"])
    );
}

#[test]
fn installed_language_maps_to_its_tesseract_code() {
    let langs = installed(&["eng", "spa"]);
    assert_eq!(tesseract_language(Some(&code("es")), &langs), "spa");
    assert_eq!(tesseract_language(Some(&code("en")), &langs), "eng");
}

#[test]
fn language_without_installed_data_falls_back_to_english() {
    let langs = installed(&["eng"]);
    assert_eq!(
        tesseract_language(Some(&code("fr")), &langs),
        TESSERACT_FALLBACK_LANGUAGE
    );
}

#[test]
fn unknown_or_missing_language_falls_back_to_english() {
    let langs = installed(&["eng", "spa"]);
    assert_eq!(
        tesseract_language(Some(&code("xx")), &langs),
        TESSERACT_FALLBACK_LANGUAGE
    );
}

#[test]
fn without_a_language_every_installed_reading_language_is_used() {
    let langs = installed(&["eng", "osd", "spa"]);
    assert_eq!(tesseract_language(None, &langs), "eng+spa");
}

#[test]
fn without_a_language_or_known_data_english_is_used() {
    let langs = installed(&["osd"]);
    assert_eq!(
        tesseract_language(None, &langs),
        TESSERACT_FALLBACK_LANGUAGE
    );
}

#[test]
fn unavailable_when_the_program_does_not_run() {
    assert!(!TesseractEngine::new(MISSING_PROGRAM).is_available());
}

#[test]
fn recognizing_without_the_program_reports_it_missing() {
    let page = RenderedPage {
        png: Vec::new(),
        width_px: 1,
        height_px: 1,
    };
    assert_eq!(
        TesseractEngine::new(MISSING_PROGRAM).recognize(&page, None),
        Err(OcrError::ModelsMissing)
    );
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

#[test]
#[ignore = "needs the tesseract program with English data on PATH"]
fn recognizes_the_scanned_prose_page_with_tesseract() {
    let engine = TesseractEngine::new(TESSERACT_PROGRAM);
    assert!(engine.is_available());
    let page = RenderedPage {
        png: std::fs::read(fixtures().join("scanned/prose-page.png")).unwrap(),
        width_px: SCANNED_PAGE_WIDTH_PX,
        height_px: SCANNED_PAGE_HEIGHT_PX,
    };

    let recognized = engine.recognize(&page, Some(&code("en"))).unwrap();

    assert_eq!(recognized.image.width_px, SCANNED_PAGE_WIDTH_PX);
    assert_eq!(recognized.image.height_px, SCANNED_PAGE_HEIGHT_PX);
    let words: HashSet<String> = recognized
        .text()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert!(words.contains("Keeper"), "{}", recognized.text());
    let blocks = ocr_blocks(&recognized.lines, PROSE_PAGE_SIZE, recognized.image);
    let opening = blocks
        .iter()
        .find(|block| {
            block.kind == BlockKind::Paragraph
                && block
                    .text
                    .starts_with("Every evening at a quarter past six")
        })
        .unwrap_or_else(|| panic!("{blocks:?}"));
    let confidence = opening.ocr_confidence.unwrap();
    println!("opening paragraph confidence {confidence}");
    assert!((0.0..=1.0).contains(&confidence));
}
