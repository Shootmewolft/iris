#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, lang, new_document, pair};
use iris_domain::document::{BlockKind, TextHash};
use iris_domain::engine::EngineId;
use iris_domain::glossary::{GlossaryHash, GlossaryTerm, Rendering};
use iris_domain::language::LanguagePair;
use iris_domain::library::{DocumentId, ExtractedBlock};
use iris_domain::ports::{DocumentRepo, GlossaryRepo, GlossaryScope, StoreError, TranslationRepo};
use iris_domain::translation::{CacheKey, PromptVersion, StoredTranslation, Timestamp, UserEdit};

const SHARED_TEXT: &str = "The cat sleeps.";
const OWN_TEXT: &str = "Only this book says this.";
const EXTRACTOR_VERSION: u32 = 1;
const FIRST_SECTION: u32 = 0;
const DURATION_MS: u64 = 900;

fn block(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Paragraph,
        text: text.to_owned(),
        rect: None,
        ocr_confidence: None,
    }
}

fn document_with(fixture: &Fixture, bytes: &[u8], texts: &[&str]) -> DocumentId {
    let id = fixture
        .store
        .upsert_document(&new_document(bytes, "/books/a.pdf", 1))
        .unwrap()
        .id;
    let blocks: Vec<ExtractedBlock> = texts.iter().map(|text| block(text)).collect();
    fixture
        .store
        .save_section(id, FIRST_SECTION, EXTRACTOR_VERSION, &blocks)
        .unwrap();
    id
}

fn save(fixture: &Fixture, text: &str, pair: LanguagePair, engine: &str) {
    fixture
        .store
        .save_translation(&StoredTranslation {
            key: CacheKey {
                text_hash: TextHash::of(text),
                pair,
                engine_id: EngineId::new(engine).unwrap(),
                prompt_version: PromptVersion(1),
                glossary_hash: GlossaryHash::empty(),
            },
            text: format!("{engine}: {text}"),
            tier: None,
            duration_ms: DURATION_MS,
            created_at: Timestamp(5),
        })
        .unwrap();
}

fn stored(fixture: &Fixture, text: &str, pair: &LanguagePair) -> usize {
    fixture
        .store
        .translations(&TextHash::of(text), pair)
        .unwrap()
        .len()
}

#[test]
fn deleting_a_document_removes_it_with_its_translations_edits_and_terms() {
    let fixture = Fixture::new();
    let id = document_with(&fixture, b"a", &[OWN_TEXT]);
    let spanish = pair("en", "es");
    save(&fixture, OWN_TEXT, spanish.clone(), "hy-mt");
    let edit = UserEdit {
        text: String::from("Solo este libro."),
        edited_at: Timestamp(9),
    };
    fixture
        .store
        .save_user_edit(id, &TextHash::of(OWN_TEXT), &lang("es"), &edit)
        .unwrap();
    let term = GlossaryTerm::new("log", Rendering::Translate(String::from("registro"))).unwrap();
    fixture
        .store
        .save_term(GlossaryScope::Document(id), &spanish, &term)
        .unwrap();

    fixture.store.delete_document(id).unwrap();

    assert_eq!(fixture.store.document(id), Err(StoreError::NotFound));
    assert!(fixture.store.documents().unwrap().is_empty());
    assert_eq!(stored(&fixture, OWN_TEXT, &spanish), 0);
    assert_eq!(
        fixture
            .store
            .user_edit(id, &TextHash::of(OWN_TEXT), &lang("es"))
            .unwrap(),
        None
    );
    assert!(
        fixture
            .store
            .terms(GlossaryScope::Document(id), &spanish)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn deleting_a_document_keeps_translations_another_document_still_uses() {
    let fixture = Fixture::new();
    let deleted = document_with(&fixture, b"a", &[SHARED_TEXT, OWN_TEXT]);
    let kept = document_with(&fixture, b"b", &[SHARED_TEXT]);
    let spanish = pair("en", "es");
    save(&fixture, SHARED_TEXT, spanish.clone(), "hy-mt");
    save(&fixture, OWN_TEXT, spanish.clone(), "hy-mt");

    fixture.store.delete_document(deleted).unwrap();

    assert_eq!(stored(&fixture, SHARED_TEXT, &spanish), 1);
    assert_eq!(stored(&fixture, OWN_TEXT, &spanish), 0);
    assert_eq!(fixture.store.documents().unwrap().len(), 1);
    assert!(
        fixture
            .store
            .section_blocks(kept, FIRST_SECTION, EXTRACTOR_VERSION)
            .unwrap()
            .is_some()
    );
}

#[test]
fn deleting_a_missing_document_is_not_found() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.store.delete_document(DocumentId(404)),
        Err(StoreError::NotFound)
    );
}

#[test]
fn forgetting_translations_drops_every_engine_for_that_target_and_keeps_the_rest() {
    let fixture = Fixture::new();
    let id = document_with(&fixture, b"a", &[OWN_TEXT]);
    let spanish = pair("en", "es");
    let french = pair("en", "fr");
    save(&fixture, OWN_TEXT, spanish.clone(), "hy-mt");
    save(&fixture, OWN_TEXT, spanish.clone(), "opus-mt");
    save(&fixture, OWN_TEXT, french.clone(), "hy-mt");
    let edit = UserEdit {
        text: String::from("Mi versión."),
        edited_at: Timestamp(9),
    };
    fixture
        .store
        .save_user_edit(id, &TextHash::of(OWN_TEXT), &lang("es"), &edit)
        .unwrap();

    fixture.store.forget_translations(id, &lang("es")).unwrap();

    assert_eq!(stored(&fixture, OWN_TEXT, &spanish), 0);
    assert_eq!(stored(&fixture, OWN_TEXT, &french), 1);
    assert_eq!(
        fixture
            .store
            .user_edit(id, &TextHash::of(OWN_TEXT), &lang("es"))
            .unwrap(),
        Some(edit)
    );
    assert!(fixture.store.document(id).is_ok());
}

#[test]
fn a_new_document_never_reuses_the_ids_of_a_deleted_one() {
    let fixture = Fixture::new();
    let deleted = document_with(&fixture, b"a", &[OWN_TEXT]);
    let deleted_block = fixture
        .store
        .section_blocks(deleted, FIRST_SECTION, EXTRACTOR_VERSION)
        .unwrap()
        .unwrap()[0]
        .id;
    fixture.store.delete_document(deleted).unwrap();

    let next = document_with(&fixture, b"b", &[OWN_TEXT]);
    let next_block = fixture
        .store
        .section_blocks(next, FIRST_SECTION, EXTRACTOR_VERSION)
        .unwrap()
        .unwrap()[0]
        .id;

    assert!(next.0 > deleted.0);
    assert!(next_block.0 > deleted_block.0);
}
