#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, new_document};
use iris_domain::document::BlockKind;
use iris_domain::library::{DocumentId, ExtractedBlock, SectionCondition};
use iris_domain::ports::DocumentRepo;

const EXTRACTOR_VERSION: u32 = 1;

fn page() -> Vec<ExtractedBlock> {
    vec![ExtractedBlock {
        kind: BlockKind::Paragraph,
        text: "A page of text.".to_owned(),
        rect: None,
        ocr_confidence: None,
    }]
}

fn document_with_pages(fixture: &Fixture, count: u32) -> DocumentId {
    let id = fixture
        .store
        .upsert_document(&new_document(b"a", "/books/a.pdf", 1))
        .unwrap()
        .id;
    for section in 0..count {
        fixture
            .store
            .save_section(id, section, EXTRACTOR_VERSION, &page())
            .unwrap();
    }
    id
}

#[test]
fn marked_sections_are_listed_by_their_condition_in_page_order() {
    let fixture = Fixture::new();
    let id = document_with_pages(&fixture, 4);

    fixture
        .store
        .mark_section(id, 3, SectionCondition::Damaged)
        .unwrap();
    fixture
        .store
        .mark_section(id, 0, SectionCondition::Scanned)
        .unwrap();
    fixture
        .store
        .mark_section(id, 1, SectionCondition::Damaged)
        .unwrap();

    assert_eq!(
        fixture.store.section_conditions(id).unwrap(),
        vec![
            (0, SectionCondition::Scanned),
            (1, SectionCondition::Damaged),
            (3, SectionCondition::Damaged),
        ]
    );
}

#[test]
fn extracting_a_section_again_clears_its_condition() {
    let fixture = Fixture::new();
    let id = document_with_pages(&fixture, 2);
    fixture
        .store
        .mark_section(id, 1, SectionCondition::Damaged)
        .unwrap();

    fixture
        .store
        .save_section(id, 1, EXTRACTOR_VERSION, &page())
        .unwrap();

    assert_eq!(fixture.store.section_conditions(id).unwrap(), vec![]);
}

#[test]
fn a_forgotten_section_is_extracted_again_next_time() {
    let fixture = Fixture::new();
    let id = document_with_pages(&fixture, 2);

    fixture.store.forget_section(id, 1).unwrap();

    assert_eq!(
        fixture
            .store
            .section_blocks(id, 1, EXTRACTOR_VERSION)
            .unwrap(),
        None
    );
    assert!(
        fixture
            .store
            .section_blocks(id, 0, EXTRACTOR_VERSION)
            .unwrap()
            .is_some()
    );
}
