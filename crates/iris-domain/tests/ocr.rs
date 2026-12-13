#![allow(clippy::unwrap_used)]

use iris_domain::document::{BlockKind, Rect};
use iris_domain::library::ExtractedBlock;
use iris_domain::ocr::{
    ImageSize, MIN_WORD_CONFIDENCE, OcrLine, OcrPage, OcrWord, PageSize, PixelRect,
    is_scanned_page, ocr_blocks, whole_page_figure,
};

const BODY_HEIGHT: f32 = 20.0;
const LINE_STEP: f32 = 26.0;
const HIGH_CONFIDENCE: f32 = 0.95;

fn page() -> PageSize {
    PageSize {
        width_pt: 400.0,
        height_pt: 600.0,
    }
}

fn image() -> ImageSize {
    ImageSize {
        width_px: 800,
        height_px: 1200,
    }
}

fn line_with(text: &str, x: f32, y: f32, width: f32, height: f32, confidence: f32) -> OcrLine {
    let words: Vec<&str> = text.split_whitespace().collect();
    let word_width = width / words.len() as f32;
    OcrLine {
        words: words
            .iter()
            .enumerate()
            .map(|(index, word)| OcrWord {
                text: (*word).to_owned(),
                bounds: PixelRect {
                    x: x + word_width * index as f32,
                    y,
                    width: word_width,
                    height,
                },
                confidence,
            })
            .collect(),
    }
}

fn line(text: &str, x: f32, y: f32, width: f32) -> OcrLine {
    line_with(text, x, y, width, BODY_HEIGHT, HIGH_CONFIDENCE)
}

fn texts(blocks: &[ExtractedBlock]) -> Vec<&str> {
    blocks.iter().map(|block| block.text.as_str()).collect()
}

fn text_block(kind: BlockKind, text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind,
        text: text.to_owned(),
        rect: Some(Rect {
            x: 40.0,
            y: 40.0,
            width: 300.0,
            height: 40.0,
        }),
        ocr_confidence: None,
    }
}

fn figure(rect: Rect) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Figure,
        text: String::new(),
        rect: Some(rect),
        ocr_confidence: None,
    }
}

#[test]
fn page_without_blocks_is_scanned() {
    assert!(is_scanned_page(&[], page()));
}

#[test]
fn page_with_only_a_page_number_is_scanned() {
    assert!(is_scanned_page(
        &[text_block(BlockKind::Paragraph, "12")],
        page()
    ));
}

#[test]
fn page_covered_by_one_image_is_scanned() {
    let full_page = figure(Rect {
        x: 0.0,
        y: 0.0,
        width: 400.0,
        height: 600.0,
    });
    assert!(is_scanned_page(&[full_page], page()));
}

#[test]
fn page_with_a_text_layer_is_not_scanned() {
    let paragraph = text_block(
        BlockKind::Paragraph,
        "Every evening at a quarter past six, Marta climbed the steps.",
    );
    assert!(!is_scanned_page(&[paragraph], page()));
}

#[test]
fn small_figure_with_short_caption_is_not_scanned() {
    let small = figure(Rect {
        x: 50.0,
        y: 50.0,
        width: 100.0,
        height: 100.0,
    });
    let caption = text_block(BlockKind::Caption, "Figure 1. Lamp.");
    assert!(!is_scanned_page(&[small, caption], page()));
}

#[test]
fn page_text_joins_recognized_lines() {
    let recognized = OcrPage {
        image: image(),
        lines: vec![
            line("The ledger", 0.0, 0.0, 100.0),
            line("was old", 0.0, 30.0, 80.0),
        ],
    };
    assert_eq!(recognized.text(), "The ledger\nwas old");
}

#[test]
fn converts_pixel_boxes_to_top_left_points() {
    let blocks = ocr_blocks(&[line("The ledger", 100.0, 200.0, 400.0)], page(), image());
    assert_eq!(
        blocks,
        vec![ExtractedBlock {
            kind: BlockKind::Paragraph,
            text: "The ledger".to_owned(),
            rect: Some(Rect {
                x: 50.0,
                y: 100.0,
                width: 200.0,
                height: 10.0,
            }),
            ocr_confidence: Some(HIGH_CONFIDENCE),
        }]
    );
}

#[test]
fn consecutive_lines_form_one_paragraph_in_reading_order() {
    let lines = [
        line("climbed the steps.", 100.0, 100.0 + LINE_STEP, 300.0),
        line("Every evening Marta", 100.0, 100.0, 600.0),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        texts(&blocks),
        vec!["Every evening Marta climbed the steps."]
    );
    assert_eq!(
        blocks[0].rect,
        Some(Rect {
            x: 50.0,
            y: 50.0,
            width: 300.0,
            height: (LINE_STEP + BODY_HEIGHT) / 2.0,
        })
    );
}

#[test]
fn vertical_gap_starts_a_new_paragraph() {
    let lines = [
        line("First paragraph ends here.", 100.0, 100.0, 600.0),
        line(
            "Second paragraph begins.",
            100.0,
            100.0 + LINE_STEP * 3.0,
            600.0,
        ),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        texts(&blocks),
        vec!["First paragraph ends here.", "Second paragraph begins."]
    );
}

#[test]
fn first_line_indent_starts_a_new_paragraph() {
    let lines = [
        line("The book was older", 100.0, 100.0, 600.0),
        line("than the lamp.", 100.0, 100.0 + LINE_STEP, 300.0),
        line("She did not write", 130.0, 100.0 + LINE_STEP * 2.0, 570.0),
        line("much at all.", 100.0, 100.0 + LINE_STEP * 3.0, 250.0),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        texts(&blocks),
        vec![
            "The book was older than the lamp.",
            "She did not write much at all."
        ]
    );
}

#[test]
fn hyphenated_line_break_is_joined() {
    let lines = [
        line("a careful keep-", 100.0, 100.0, 600.0),
        line("er notices", 100.0, 100.0 + LINE_STEP, 300.0),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(texts(&blocks), vec!["a careful keeper notices"]);
}

#[test]
fn tall_short_line_is_a_heading() {
    let lines = [
        line_with(
            "Chapter One",
            100.0,
            60.0,
            400.0,
            BODY_HEIGHT * 2.0,
            HIGH_CONFIDENCE,
        ),
        line("Every evening Marta", 100.0, 140.0, 600.0),
        line("climbed the steps.", 100.0, 140.0 + LINE_STEP, 300.0),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        blocks
            .iter()
            .map(|block| (block.kind, block.text.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (BlockKind::Heading, "Chapter One"),
            (
                BlockKind::Paragraph,
                "Every evening Marta climbed the steps."
            ),
        ]
    );
}

#[test]
fn left_column_is_read_before_right_column() {
    let mut lines = Vec::new();
    for row in 0..4 {
        let y = 300.0 + LINE_STEP * row as f32;
        lines.push(line(&format!("right{row}"), 420.0, y, 330.0));
        lines.push(line(&format!("left{row}"), 50.0, y, 330.0));
    }
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        texts(&blocks),
        vec!["left0 left1 left2 left3", "right0 right1 right2 right3"]
    );
}

#[test]
fn spanning_title_precedes_both_columns() {
    let mut lines = vec![line("A title across the page", 50.0, 200.0, 700.0)];
    for row in 0..4 {
        let y = 300.0 + LINE_STEP * row as f32;
        lines.push(line(&format!("right{row}"), 420.0, y, 330.0));
        lines.push(line(&format!("left{row}"), 50.0, y, 330.0));
    }
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        texts(&blocks),
        vec![
            "A title across the page",
            "left0 left1 left2 left3",
            "right0 right1 right2 right3"
        ]
    );
}

#[test]
fn words_below_min_confidence_are_dropped() {
    let noise = MIN_WORD_CONFIDENCE / 2.0;
    let mut speckled = line("The ledger", 100.0, 100.0, 400.0);
    speckled.words.push(OcrWord {
        text: "~".to_owned(),
        bounds: PixelRect {
            x: 520.0,
            y: 100.0,
            width: 10.0,
            height: BODY_HEIGHT,
        },
        confidence: noise,
    });
    let lines = [
        speckled,
        line_with(
            "smudge",
            100.0,
            100.0 + LINE_STEP,
            200.0,
            BODY_HEIGHT,
            noise,
        ),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(texts(&blocks), vec!["The ledger"]);
}

#[test]
fn paragraph_confidence_is_the_mean_of_its_kept_words() {
    let mut first = line_with("The ledger", 100.0, 100.0, 400.0, BODY_HEIGHT, 0.9);
    first.words.push(OcrWord {
        text: "~".to_owned(),
        bounds: PixelRect {
            x: 520.0,
            y: 100.0,
            width: 10.0,
            height: BODY_HEIGHT,
        },
        confidence: MIN_WORD_CONFIDENCE / 2.0,
    });
    let lines = [
        first,
        line_with(
            "was open",
            100.0,
            100.0 + LINE_STEP,
            400.0,
            BODY_HEIGHT,
            0.6,
        ),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(texts(&blocks), vec!["The ledger was open"]);
    let confidence = blocks[0].ocr_confidence.unwrap();
    assert!((confidence - 0.75).abs() < 1e-5, "confidence {confidence}");
}

#[test]
fn each_paragraph_carries_its_own_confidence() {
    let lines = [
        line_with("The ledger", 100.0, 100.0, 400.0, BODY_HEIGHT, 0.9),
        line_with(
            "Marta wrote",
            100.0,
            100.0 + LINE_STEP * 3.0,
            400.0,
            BODY_HEIGHT,
            0.7,
        ),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    let confidences: Vec<f32> = blocks
        .iter()
        .map(|block| block.ocr_confidence.unwrap())
        .collect();
    assert_eq!(texts(&blocks), vec!["The ledger", "Marta wrote"]);
    assert!((confidences[0] - 0.9).abs() < 1e-5);
    assert!((confidences[1] - 0.7).abs() < 1e-5);
}

#[test]
fn whole_page_figure_has_no_ocr_confidence() {
    assert_eq!(whole_page_figure(page()).ocr_confidence, None);
}

#[test]
fn lines_without_letters_or_digits_are_dropped() {
    let lines = [
        line("| , .", 100.0, 100.0, 50.0),
        line("The ledger", 100.0, 100.0 + LINE_STEP * 3.0, 400.0),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(texts(&blocks), vec!["The ledger"]);
}

#[test]
fn empty_image_yields_no_blocks() {
    let empty = ImageSize {
        width_px: 0,
        height_px: 0,
    };
    assert!(ocr_blocks(&[line("The ledger", 0.0, 0.0, 10.0)], page(), empty).is_empty());
}

#[test]
fn descender_height_variation_keeps_one_paragraph() {
    let lines = [
        line("Every evening Marta", 100.0, 100.0, 600.0),
        line_with(
            "hoped the ships",
            100.0,
            126.0,
            600.0,
            27.0,
            HIGH_CONFIDENCE,
        ),
        line("came home.", 100.0, 160.0, 300.0),
    ];
    let blocks = ocr_blocks(&lines, page(), image());
    assert_eq!(
        texts(&blocks),
        vec!["Every evening Marta hoped the ships came home."]
    );
}
