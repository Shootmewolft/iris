#![allow(clippy::unwrap_used)]

use iris_domain::book::{
    BookBlock, BookChapter, BookHeading, ExportFormat, ExportRange, chapters_from_blocks,
};
use iris_domain::document::BlockKind;

fn block(kind: BlockKind, text: &str) -> BookBlock {
    BookBlock::new(kind, text)
}

fn heading(text: &str) -> BookHeading {
    BookHeading {
        text: text.to_owned(),
        original: None,
    }
}

#[test]
fn no_blocks_yield_no_chapters() {
    assert_eq!(chapters_from_blocks(Vec::new()), Vec::<BookChapter>::new());
}

#[test]
fn blocks_before_any_heading_form_an_untitled_chapter() {
    let chapters = chapters_from_blocks(vec![
        block(BlockKind::Paragraph, "Preface"),
        block(BlockKind::Heading, "One"),
        block(BlockKind::Paragraph, "Body"),
    ]);

    assert_eq!(
        chapters,
        vec![
            BookChapter {
                title: None,
                blocks: vec![block(BlockKind::Paragraph, "Preface")],
            },
            BookChapter {
                title: Some(heading("One")),
                blocks: vec![block(BlockKind::Paragraph, "Body")],
            },
        ]
    );
}

#[test]
fn each_heading_after_body_content_starts_a_new_chapter() {
    let chapters = chapters_from_blocks(vec![
        block(BlockKind::Heading, "One"),
        block(BlockKind::Paragraph, "First"),
        block(BlockKind::Heading, "Two"),
        block(BlockKind::Paragraph, "Second"),
    ]);

    assert_eq!(
        chapters,
        vec![
            BookChapter {
                title: Some(heading("One")),
                blocks: vec![block(BlockKind::Paragraph, "First")],
            },
            BookChapter {
                title: Some(heading("Two")),
                blocks: vec![block(BlockKind::Paragraph, "Second")],
            },
        ]
    );
}

#[test]
fn heading_right_after_the_chapter_title_stays_inside_the_chapter() {
    let chapters = chapters_from_blocks(vec![
        block(BlockKind::Heading, "Chapter 1"),
        block(BlockKind::Heading, "The beginning"),
        block(BlockKind::Paragraph, "Body"),
    ]);

    assert_eq!(
        chapters,
        vec![BookChapter {
            title: Some(heading("Chapter 1")),
            blocks: vec![
                block(BlockKind::Heading, "The beginning"),
                block(BlockKind::Paragraph, "Body"),
            ],
        }]
    );
}

#[test]
fn chapter_title_keeps_the_heading_original() {
    let chapters = chapters_from_blocks(vec![
        block(BlockKind::Heading, "Uno").with_original("One"),
        block(BlockKind::Paragraph, "Cuerpo"),
    ]);

    assert_eq!(
        chapters[0].title,
        Some(BookHeading {
            text: "Uno".to_owned(),
            original: Some("One".to_owned()),
        })
    );
}

#[test]
fn trailing_heading_without_body_still_forms_a_chapter() {
    let chapters = chapters_from_blocks(vec![
        block(BlockKind::Paragraph, "Body"),
        block(BlockKind::Heading, "Appendix"),
    ]);

    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[1].title, Some(heading("Appendix")));
    assert!(chapters[1].blocks.is_empty());
}

#[test]
fn export_formats_map_to_file_extensions() {
    assert_eq!(ExportFormat::Markdown.extension(), "md");
    assert_eq!(ExportFormat::Html.extension(), "html");
    assert_eq!(ExportFormat::Epub.extension(), "epub");
    assert_eq!(ExportFormat::Pdf.extension(), "pdf");
}

#[test]
fn original_is_shown_when_it_differs_from_the_text() {
    let translated = block(BlockKind::Paragraph, "Hola").with_original("Hello");

    assert_eq!(translated.distinct_original(), Some("Hello"));
}

#[test]
fn original_equal_to_the_text_is_not_shown() {
    let untouched = block(BlockKind::Code, "let x = 1;").with_original(" let x = 1; ");

    assert_eq!(untouched.distinct_original(), None);
}

#[test]
fn blank_original_is_not_shown() {
    let blank = block(BlockKind::Paragraph, "Hola").with_original("  ");

    assert_eq!(blank.distinct_original(), None);
}

#[test]
fn whole_book_range_covers_every_section() {
    assert_eq!(ExportRange::WholeBook.sections(4), Some(0..4));
}

#[test]
fn section_range_covers_the_chosen_sections_inclusively() {
    assert_eq!(
        ExportRange::Sections { first: 1, last: 2 }.sections(4),
        Some(1..3)
    );
}

#[test]
fn section_range_outside_the_document_or_reversed_is_rejected() {
    assert_eq!(
        ExportRange::Sections { first: 2, last: 4 }.sections(4),
        None
    );
    assert_eq!(
        ExportRange::Sections { first: 3, last: 1 }.sections(4),
        None
    );
}
