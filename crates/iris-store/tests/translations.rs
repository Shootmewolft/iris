#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, lang, new_document, pair};
use iris_domain::document::TextHash;
use iris_domain::engine::{EngineId, Tier};
use iris_domain::glossary::{Glossary, GlossaryHash, GlossaryTerm, Rendering};
use iris_domain::language::LanguagePair;
use iris_domain::library::DocumentId;
use iris_domain::ports::{DocumentRepo, TranslationRepo};
use iris_domain::translation::{CacheKey, PromptVersion, StoredTranslation, Timestamp, UserEdit};

const SOURCE_TEXT: &str = "The cat sleeps.";

const STORED_DURATION_MS: u64 = 1_200;

fn applied_glossary_hash() -> GlossaryHash {
    let term = GlossaryTerm::new("cat", Rendering::Translate(String::from("gato"))).unwrap();
    Glossary::new(pair("en", "es"), vec![term])
        .applied_to(SOURCE_TEXT)
        .hash()
}

fn translation(
    engine: &str,
    pair: LanguagePair,
    tier: Option<Tier>,
    glossary_hash: GlossaryHash,
    text: &str,
    created_at: i64,
) -> StoredTranslation {
    StoredTranslation {
        key: CacheKey {
            text_hash: TextHash::of(SOURCE_TEXT),
            pair,
            engine_id: EngineId::new(engine).unwrap(),
            prompt_version: PromptVersion(3),
            glossary_hash,
        },
        text: text.to_owned(),
        tier,
        duration_ms: STORED_DURATION_MS,
        created_at: Timestamp(created_at),
    }
}

fn sorted(mut translations: Vec<StoredTranslation>) -> Vec<StoredTranslation> {
    translations.sort_by(|a, b| a.key.engine_id.cmp(&b.key.engine_id));
    translations
}

fn document_id(fixture: &Fixture, bytes: &[u8]) -> DocumentId {
    fixture
        .store
        .upsert_document(&new_document(bytes, "/a.pdf", 1))
        .unwrap()
        .id
}

#[test]
fn translations_round_trip_with_tier_none_and_glossary_hash() {
    let fixture = Fixture::new();
    let with_glossary = translation(
        "llama",
        pair("en", "es"),
        Some(Tier::High),
        applied_glossary_hash(),
        "El gato duerme.",
        5,
    );
    let without_tier = translation(
        "external",
        pair("en", "es"),
        None,
        GlossaryHash::empty(),
        "El gato duerme",
        6,
    );

    fixture.store.save_translation(&with_glossary).unwrap();
    fixture.store.save_translation(&without_tier).unwrap();

    let found = fixture
        .store
        .translations(&TextHash::of(SOURCE_TEXT), &pair("en", "es"))
        .unwrap();
    assert_eq!(sorted(found), vec![without_tier, with_glossary]);
}

#[test]
fn save_translation_replaces_same_key() {
    let fixture = Fixture::new();
    let first = translation(
        "llama",
        pair("en", "es"),
        None,
        GlossaryHash::empty(),
        "uno",
        1,
    );
    let second = translation(
        "llama",
        pair("en", "es"),
        Some(Tier::Max),
        GlossaryHash::empty(),
        "dos",
        2,
    );

    fixture.store.save_translation(&first).unwrap();
    fixture.store.save_translation(&second).unwrap();

    let found = fixture
        .store
        .translations(&TextHash::of(SOURCE_TEXT), &pair("en", "es"))
        .unwrap();
    assert_eq!(found, vec![second]);
}

#[test]
fn translations_differing_in_glossary_hash_coexist() {
    let fixture = Fixture::new();
    let plain = translation(
        "llama",
        pair("en", "es"),
        None,
        GlossaryHash::empty(),
        "a",
        1,
    );
    let glossed = translation(
        "llama",
        pair("en", "es"),
        None,
        applied_glossary_hash(),
        "b",
        2,
    );

    fixture.store.save_translation(&plain).unwrap();
    fixture.store.save_translation(&glossed).unwrap();

    let found = fixture
        .store
        .translations(&TextHash::of(SOURCE_TEXT), &pair("en", "es"))
        .unwrap();
    assert_eq!(found.len(), 2);
    assert!(found.contains(&plain));
    assert!(found.contains(&glossed));
}

#[test]
fn translations_are_filtered_by_language_pair_and_text_hash() {
    let fixture = Fixture::new();
    let spanish = translation(
        "llama",
        pair("en", "es"),
        None,
        GlossaryHash::empty(),
        "es",
        1,
    );
    let french = translation(
        "llama",
        pair("en", "fr"),
        None,
        GlossaryHash::empty(),
        "fr",
        1,
    );
    let from_german = translation(
        "llama",
        pair("de", "es"),
        None,
        GlossaryHash::empty(),
        "de",
        1,
    );
    for item in [&spanish, &french, &from_german] {
        fixture.store.save_translation(item).unwrap();
    }

    let store = &fixture.store;
    let hash = TextHash::of(SOURCE_TEXT);
    assert_eq!(
        store.translations(&hash, &pair("en", "es")).unwrap(),
        vec![spanish]
    );
    assert_eq!(
        store.translations(&hash, &pair("en", "fr")).unwrap(),
        vec![french]
    );
    assert_eq!(
        store.translations(&hash, &pair("de", "es")).unwrap(),
        vec![from_german]
    );
    assert!(
        store
            .translations(&hash, &pair("it", "es"))
            .unwrap()
            .is_empty()
    );
    assert!(
        store
            .translations(&TextHash::of("other"), &pair("en", "es"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn user_edit_round_trips_and_is_scoped_by_document_and_target() {
    let fixture = Fixture::new();
    let document = document_id(&fixture, b"one");
    let other_document = document_id(&fixture, b"two");
    let hash = TextHash::of(SOURCE_TEXT);
    let edit = UserEdit {
        text: String::from("El gato duerme, editado."),
        edited_at: Timestamp(42),
    };
    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("es"))
            .unwrap(),
        None
    );

    fixture
        .store
        .save_user_edit(document, &hash, &lang("es"), &edit)
        .unwrap();

    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("es"))
            .unwrap(),
        Some(edit)
    );
    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("fr"))
            .unwrap(),
        None
    );
    assert_eq!(
        fixture
            .store
            .user_edit(other_document, &hash, &lang("es"))
            .unwrap(),
        None
    );
}

#[test]
fn saving_user_edit_again_replaces_it() {
    let fixture = Fixture::new();
    let document = document_id(&fixture, b"one");
    let hash = TextHash::of(SOURCE_TEXT);
    let first = UserEdit {
        text: String::from("uno"),
        edited_at: Timestamp(1),
    };
    let second = UserEdit {
        text: String::from("dos"),
        edited_at: Timestamp(2),
    };

    fixture
        .store
        .save_user_edit(document, &hash, &lang("es"), &first)
        .unwrap();
    fixture
        .store
        .save_user_edit(document, &hash, &lang("es"), &second)
        .unwrap();

    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("es"))
            .unwrap(),
        Some(second)
    );
}

#[test]
fn engine_translation_never_overwrites_user_edit() {
    let fixture = Fixture::new();
    let document = document_id(&fixture, b"one");
    let hash = TextHash::of(SOURCE_TEXT);
    let edit = UserEdit {
        text: String::from("mine"),
        edited_at: Timestamp(1),
    };
    fixture
        .store
        .save_user_edit(document, &hash, &lang("es"), &edit)
        .unwrap();

    let engine_output = translation(
        "llama",
        pair("en", "es"),
        None,
        GlossaryHash::empty(),
        "x",
        9,
    );
    fixture.store.save_translation(&engine_output).unwrap();

    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("es"))
            .unwrap(),
        Some(edit)
    );
}

#[test]
fn deleting_a_user_edit_removes_only_that_document_and_target() {
    let fixture = Fixture::new();
    let document = document_id(&fixture, b"one");
    let other_document = document_id(&fixture, b"two");
    let hash = TextHash::of(SOURCE_TEXT);
    let edit = UserEdit {
        text: String::from("mía"),
        edited_at: Timestamp(5),
    };
    for (owner, target) in [(document, "es"), (document, "fr"), (other_document, "es")] {
        fixture
            .store
            .save_user_edit(owner, &hash, &lang(target), &edit)
            .unwrap();
    }

    fixture
        .store
        .delete_user_edit(document, &hash, &lang("es"))
        .unwrap();

    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("es"))
            .unwrap(),
        None
    );
    assert_eq!(
        fixture
            .store
            .user_edit(document, &hash, &lang("fr"))
            .unwrap(),
        Some(edit.clone())
    );
    assert_eq!(
        fixture
            .store
            .user_edit(other_document, &hash, &lang("es"))
            .unwrap(),
        Some(edit)
    );
}

#[test]
fn deleting_a_missing_user_edit_is_not_an_error() {
    let fixture = Fixture::new();
    let document = document_id(&fixture, b"one");
    assert_eq!(
        fixture
            .store
            .delete_user_edit(document, &TextHash::of(SOURCE_TEXT), &lang("es")),
        Ok(())
    );
}
