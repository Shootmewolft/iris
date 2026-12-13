#![allow(clippy::expect_used)]

mod common;

use common::{DOCX, EPUB, HTML, MARKDOWN, ODT, TEXT, all_blocks, fixture, render};
use iris_domain::ports::DocumentSource;
use iris_formats::FormatSource;

fn title(name: &str) -> Option<String> {
    FormatSource::new()
        .probe(&fixture(name), None)
        .expect("probe")
        .title
}

#[test]
fn docx_blocks() {
    insta::assert_snapshot!(render(&all_blocks(&fixture(DOCX))));
}

#[test]
fn epub_blocks_one_section_per_spine_item() {
    insta::assert_snapshot!(render(&all_blocks(&fixture(EPUB))));
}

#[test]
fn odt_blocks() {
    insta::assert_snapshot!(render(&all_blocks(&fixture(ODT))));
}

#[test]
fn markdown_blocks() {
    insta::assert_snapshot!(render(&all_blocks(&fixture(MARKDOWN))));
}

#[test]
fn text_blocks() {
    insta::assert_snapshot!(render(&all_blocks(&fixture(TEXT))));
}

#[test]
fn html_blocks_skip_scripts_styles_and_navigation() {
    insta::assert_snapshot!(render(&all_blocks(&fixture(HTML))));
}

#[test]
fn titles_come_from_metadata() {
    assert_eq!(
        [DOCX, EPUB, ODT, MARKDOWN, TEXT, HTML].map(title),
        [
            Some("Field Notes on Tidal Gardens".to_owned()),
            Some("A Lighthouse Logbook".to_owned()),
            Some("Orchard Ledger".to_owned()),
            Some("Notes on Sourdough".to_owned()),
            None,
            Some("Mapping Old Trails".to_owned()),
        ]
    );
}

#[test]
fn epub_note_references_stay_out_of_paragraph_text() {
    let blocks = FormatSource::new()
        .extract_section(&fixture(EPUB), 1, None)
        .expect("extract");
    assert_eq!(
        blocks[1].text,
        "Waves reached the gallery rail by midnight."
    );
}
