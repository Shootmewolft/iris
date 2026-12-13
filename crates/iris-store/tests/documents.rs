#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::PathBuf;

use common::{Fixture, content_hash, lang, new_document};
use iris_domain::document::{BlockKind, Rect, TextHash};
use iris_domain::library::{DocumentFormat, DocumentId, ExtractedBlock, SectionKind};
use iris_domain::ports::{DocumentRepo, StoreError};
use iris_domain::translation::Timestamp;
use iris_store::SqliteStore;

const EXPECTED_SCHEMA_VERSION: i64 = 5;
const EXPECTED_JOURNAL_MODE: &str = "wal";

fn paragraph(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Paragraph,
        text: text.to_owned(),
        rect: Some(Rect {
            x: 1.5,
            y: 2.25,
            width: 300.0,
            height: 40.75,
        }),
        ocr_confidence: None,
    }
}

#[test]
fn migrations_apply_on_fresh_db_and_reopening_keeps_data() {
    let fixture = Fixture::new();
    let saved = fixture
        .store
        .upsert_document(&new_document(b"doc", "/books/a.pdf", 10))
        .unwrap();
    let path = fixture.db_path();
    drop(fixture.store);

    let reopened = SqliteStore::open(&path).unwrap();
    assert_eq!(reopened.document(saved.id).unwrap(), saved);
    drop(reopened);
    let again = SqliteStore::open(&path).unwrap();
    assert_eq!(again.documents().unwrap(), vec![saved]);
    drop(again);

    let raw = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = raw
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    let journal: String = raw
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, EXPECTED_SCHEMA_VERSION);
    assert_eq!(journal, EXPECTED_JOURNAL_MODE);
}

#[test]
fn in_memory_store_is_usable() {
    let store = SqliteStore::open_in_memory().unwrap();
    let saved = store
        .upsert_document(&new_document(b"doc", "/a.pdf", 1))
        .unwrap();
    assert_eq!(store.document(saved.id).unwrap(), saved);
}

#[test]
fn upsert_creates_record_with_every_field() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/books/a.pdf", 10))
        .unwrap();

    assert_eq!(record.content_hash, content_hash(b"doc"));
    assert_eq!(record.format, DocumentFormat::Pdf);
    assert_eq!(record.title.as_deref(), Some("A Title"));
    assert_eq!(record.path, PathBuf::from("/books/a.pdf"));
    assert_eq!(record.section_kind, SectionKind::Page);
    assert_eq!(record.section_count, 12);
    assert_eq!(record.source_lang, Some(lang("en")));
    assert_eq!(record.target_lang, lang("es"));
    assert_eq!(record.last_section, 0);
    assert_eq!(record.opened_at, Timestamp(10));
    assert_eq!(fixture.store.document(record.id).unwrap(), record);
}

#[test]
fn upsert_by_content_hash_reuses_record_and_updates_path_and_opened_at() {
    let fixture = Fixture::new();
    let first = fixture
        .store
        .upsert_document(&new_document(b"doc", "/books/a.pdf", 10))
        .unwrap();
    fixture
        .store
        .save_position(first.id, 7, Timestamp(11))
        .unwrap();
    fixture
        .store
        .set_source_lang(first.id, &lang("fr"))
        .unwrap();

    let mut moved = new_document(b"doc", "/moved/a.pdf", 20);
    moved.source_lang = Some(lang("de"));
    moved.target_lang = lang("pt");
    let second = fixture.store.upsert_document(&moved).unwrap();

    assert_eq!(second.id, first.id);
    assert_eq!(second.path, PathBuf::from("/moved/a.pdf"));
    assert_eq!(second.opened_at, Timestamp(20));
    assert_eq!(second.last_section, 7);
    assert_eq!(second.source_lang, Some(lang("fr")));
    assert_eq!(second.target_lang, lang("es"));
    assert_eq!(fixture.store.documents().unwrap(), vec![second]);
}

#[test]
fn documents_are_ordered_by_opened_at_descending() {
    let fixture = Fixture::new();
    let old = fixture
        .store
        .upsert_document(&new_document(b"old", "/old.pdf", 10))
        .unwrap();
    let new = fixture
        .store
        .upsert_document(&new_document(b"new", "/new.pdf", 30))
        .unwrap();
    let middle = fixture
        .store
        .upsert_document(&new_document(b"middle", "/middle.pdf", 20))
        .unwrap();

    let ids: Vec<DocumentId> = fixture
        .store
        .documents()
        .unwrap()
        .into_iter()
        .map(|record| record.id)
        .collect();
    assert_eq!(ids, vec![new.id, middle.id, old.id]);
}

#[test]
fn missing_document_is_not_found() {
    let fixture = Fixture::new();
    let missing = DocumentId(404);
    assert_eq!(fixture.store.document(missing), Err(StoreError::NotFound));
    assert_eq!(
        fixture.store.save_position(missing, 1, Timestamp(1)),
        Err(StoreError::NotFound)
    );
    assert_eq!(
        fixture.store.set_source_lang(missing, &lang("en")),
        Err(StoreError::NotFound)
    );
    assert_eq!(
        fixture.store.save_section(missing, 0, 1, &[paragraph("x")]),
        Err(StoreError::NotFound)
    );
}

#[test]
fn position_is_saved_and_restored() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/a.pdf", 10))
        .unwrap();

    fixture
        .store
        .save_position(record.id, 5, Timestamp(12))
        .unwrap();

    let restored = fixture.store.document(record.id).unwrap();
    assert_eq!(restored.last_section, 5);
    assert_eq!(restored.opened_at, Timestamp(10));
}

#[test]
fn source_lang_can_be_set_after_detection() {
    let fixture = Fixture::new();
    let mut unknown = new_document(b"doc", "/a.pdf", 10);
    unknown.source_lang = None;
    let record = fixture.store.upsert_document(&unknown).unwrap();
    assert_eq!(record.source_lang, None);

    fixture
        .store
        .set_source_lang(record.id, &lang("it"))
        .unwrap();

    assert_eq!(
        fixture.store.document(record.id).unwrap().source_lang,
        Some(lang("it"))
    );
}

#[test]
fn section_never_extracted_is_a_cache_miss() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/a.pdf", 10))
        .unwrap();
    assert_eq!(fixture.store.section_blocks(record.id, 0, 1).unwrap(), None);
}

#[test]
fn save_section_returns_stored_blocks_in_order_with_hashes() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/a.pdf", 10))
        .unwrap();
    let extracted = vec![
        ExtractedBlock {
            kind: BlockKind::Heading,
            text: String::from("Title"),
            rect: None,
            ocr_confidence: None,
        },
        paragraph("First   paragraph"),
    ];

    let stored = fixture
        .store
        .save_section(record.id, 3, 2, &extracted)
        .unwrap();

    assert_eq!(stored.len(), 2);
    assert_ne!(stored[0].id, stored[1].id);
    for (order, (block, source)) in stored.iter().zip(&extracted).enumerate() {
        assert_eq!(block.document_id, record.id);
        assert_eq!(block.section, 3);
        assert_eq!(block.order, u32::try_from(order).unwrap());
        assert_eq!(block.kind, source.kind);
        assert_eq!(block.text, source.text);
        assert_eq!(block.text_hash, TextHash::of(&source.text));
        assert_eq!(block.rect, source.rect);
    }
    assert_eq!(
        fixture.store.section_blocks(record.id, 3, 2).unwrap(),
        Some(stored)
    );
}

#[test]
fn ocr_confidence_survives_saving_and_reopening_the_store() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/scan.pdf", 10))
        .unwrap();
    let recognized = ExtractedBlock {
        ocr_confidence: Some(0.625),
        ..paragraph("Recognized paragraph")
    };
    let extracted = vec![recognized, paragraph("Text layer paragraph")];

    let stored = fixture
        .store
        .save_section(record.id, 0, 1, &extracted)
        .unwrap();
    assert_eq!(stored[0].ocr_confidence, Some(0.625));
    assert_eq!(stored[1].ocr_confidence, None);

    let path = fixture.db_path();
    drop(fixture.store);
    let reopened = SqliteStore::open(&path).unwrap();
    let loaded = reopened.section_blocks(record.id, 0, 1).unwrap().unwrap();
    assert_eq!(loaded[0].ocr_confidence, Some(0.625));
    assert_eq!(loaded[1].ocr_confidence, None);
    assert_eq!(loaded, stored);
}

#[test]
fn section_extracted_with_other_extractor_version_is_a_cache_miss() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/a.pdf", 10))
        .unwrap();
    fixture
        .store
        .save_section(record.id, 0, 1, &[paragraph("old")])
        .unwrap();

    assert_eq!(fixture.store.section_blocks(record.id, 0, 2).unwrap(), None);
    assert!(
        fixture
            .store
            .section_blocks(record.id, 0, 1)
            .unwrap()
            .is_some()
    );
    assert_eq!(fixture.store.section_blocks(record.id, 1, 1).unwrap(), None);
}

#[test]
fn save_section_replaces_previous_blocks_of_that_section_only() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/a.pdf", 10))
        .unwrap();
    let other = fixture
        .store
        .save_section(record.id, 1, 1, &[paragraph("neighbour")])
        .unwrap();
    fixture
        .store
        .save_section(
            record.id,
            0,
            1,
            &[paragraph("a"), paragraph("b"), paragraph("c")],
        )
        .unwrap();

    let replaced = fixture
        .store
        .save_section(record.id, 0, 2, &[paragraph("only")])
        .unwrap();

    assert_eq!(replaced.len(), 1);
    assert_eq!(replaced[0].text, "only");
    assert_eq!(replaced[0].order, 0);
    assert_eq!(
        fixture.store.section_blocks(record.id, 0, 2).unwrap(),
        Some(replaced)
    );
    assert_eq!(fixture.store.section_blocks(record.id, 0, 1).unwrap(), None);
    assert_eq!(
        fixture.store.section_blocks(record.id, 1, 1).unwrap(),
        Some(other)
    );
}

#[test]
fn empty_section_is_cached_as_empty() {
    let fixture = Fixture::new();
    let record = fixture
        .store
        .upsert_document(&new_document(b"doc", "/a.pdf", 10))
        .unwrap();

    let stored = fixture.store.save_section(record.id, 0, 1, &[]).unwrap();

    assert!(stored.is_empty());
    assert_eq!(
        fixture.store.section_blocks(record.id, 0, 1).unwrap(),
        Some(Vec::new())
    );
}

#[test]
fn store_is_shareable_across_threads() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SqliteStore>();
}

#[test]
fn every_document_format_and_section_kind_round_trips() {
    use iris_domain::library::{DocumentFormat, SectionKind};
    let fixture = Fixture::new();
    let cases = [
        (DocumentFormat::Pdf, SectionKind::Page),
        (DocumentFormat::Docx, SectionKind::Part),
        (DocumentFormat::Epub, SectionKind::Chapter),
        (DocumentFormat::Odt, SectionKind::Part),
        (DocumentFormat::Markdown, SectionKind::Part),
        (DocumentFormat::Text, SectionKind::Part),
        (DocumentFormat::Html, SectionKind::Part),
    ];
    for (index, (format, section_kind)) in cases.into_iter().enumerate() {
        let mut document = new_document(format!("doc-{index}").as_bytes(), "/books/x", 1);
        document.info.format = format;
        document.info.section_kind = section_kind;
        let saved = fixture.store.upsert_document(&document).unwrap();
        let loaded = fixture.store.document(saved.id).unwrap();
        assert_eq!((loaded.format, loaded.section_kind), (format, section_kind));
    }
}
