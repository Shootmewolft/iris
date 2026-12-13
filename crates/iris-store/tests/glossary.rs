#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, new_document, pair};
use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::ports::{DocumentRepo, GlossaryRepo, GlossaryScope};

fn translate(source: &str, target: &str) -> GlossaryTerm {
    GlossaryTerm::new(source, Rendering::Translate(target.to_owned())).unwrap()
}

fn keep(source: &str) -> GlossaryTerm {
    GlossaryTerm::new(source, Rendering::KeepOriginal).unwrap()
}

fn document_scope(fixture: &Fixture, bytes: &[u8]) -> GlossaryScope {
    let record = fixture
        .store
        .upsert_document(&new_document(bytes, "/a.pdf", 1))
        .unwrap();
    GlossaryScope::Document(record.id)
}

#[test]
fn global_terms_round_trip_both_renderings() {
    let fixture = Fixture::new();
    let english_spanish = pair("en", "es");
    let kernel = translate("kernel", "núcleo");
    let rust = keep("Rust");

    fixture
        .store
        .save_term(GlossaryScope::Global, &english_spanish, &kernel)
        .unwrap();
    fixture
        .store
        .save_term(GlossaryScope::Global, &english_spanish, &rust)
        .unwrap();

    let terms = fixture
        .store
        .terms(GlossaryScope::Global, &english_spanish)
        .unwrap();
    assert_eq!(terms.len(), 2);
    assert!(terms.contains(&kernel));
    assert!(terms.contains(&rust));
}

#[test]
fn global_and_document_scopes_are_separate() {
    let fixture = Fixture::new();
    let english_spanish = pair("en", "es");
    let document = document_scope(&fixture, b"one");
    let other_document = document_scope(&fixture, b"two");
    let global = translate("kernel", "núcleo");
    let own = translate("kernel", "kernel del sistema");

    fixture
        .store
        .save_term(GlossaryScope::Global, &english_spanish, &global)
        .unwrap();
    fixture
        .store
        .save_term(document, &english_spanish, &own)
        .unwrap();

    assert_eq!(
        fixture
            .store
            .terms(GlossaryScope::Global, &english_spanish)
            .unwrap(),
        vec![global]
    );
    assert_eq!(
        fixture.store.terms(document, &english_spanish).unwrap(),
        vec![own]
    );
    assert!(
        fixture
            .store
            .terms(other_document, &english_spanish)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn terms_are_separated_by_language_pair() {
    let fixture = Fixture::new();
    let spanish = translate("kernel", "núcleo");
    let french = translate("kernel", "noyau");

    fixture
        .store
        .save_term(GlossaryScope::Global, &pair("en", "es"), &spanish)
        .unwrap();
    fixture
        .store
        .save_term(GlossaryScope::Global, &pair("en", "fr"), &french)
        .unwrap();

    assert_eq!(
        fixture
            .store
            .terms(GlossaryScope::Global, &pair("en", "es"))
            .unwrap(),
        vec![spanish]
    );
    assert_eq!(
        fixture
            .store
            .terms(GlossaryScope::Global, &pair("en", "fr"))
            .unwrap(),
        vec![french]
    );
}

#[test]
fn saving_same_term_replaces_rendering() {
    let fixture = Fixture::new();
    let english_spanish = pair("en", "es");

    fixture
        .store
        .save_term(
            GlossaryScope::Global,
            &english_spanish,
            &translate("Rust", "Óxido"),
        )
        .unwrap();
    fixture
        .store
        .save_term(GlossaryScope::Global, &english_spanish, &keep("Rust"))
        .unwrap();

    assert_eq!(
        fixture
            .store
            .terms(GlossaryScope::Global, &english_spanish)
            .unwrap(),
        vec![keep("Rust")]
    );
}

#[test]
fn delete_removes_only_the_term_in_that_scope_and_pair() {
    let fixture = Fixture::new();
    let english_spanish = pair("en", "es");
    let english_french = pair("en", "fr");
    let document = document_scope(&fixture, b"one");
    let kernel = translate("kernel", "núcleo");
    let rust = keep("Rust");

    fixture
        .store
        .save_term(GlossaryScope::Global, &english_spanish, &kernel)
        .unwrap();
    fixture
        .store
        .save_term(GlossaryScope::Global, &english_spanish, &rust)
        .unwrap();
    fixture
        .store
        .save_term(document, &english_spanish, &kernel)
        .unwrap();
    fixture
        .store
        .save_term(GlossaryScope::Global, &english_french, &kernel)
        .unwrap();

    fixture
        .store
        .delete_term(GlossaryScope::Global, &english_spanish, "kernel")
        .unwrap();

    assert_eq!(
        fixture
            .store
            .terms(GlossaryScope::Global, &english_spanish)
            .unwrap(),
        vec![rust]
    );
    assert_eq!(
        fixture.store.terms(document, &english_spanish).unwrap(),
        vec![kernel.clone()]
    );
    assert_eq!(
        fixture
            .store
            .terms(GlossaryScope::Global, &english_french)
            .unwrap(),
        vec![kernel]
    );
}

#[test]
fn deleting_missing_term_is_a_no_op() {
    let fixture = Fixture::new();
    fixture
        .store
        .delete_term(GlossaryScope::Global, &pair("en", "es"), "absent")
        .unwrap();
    assert!(
        fixture
            .store
            .terms(GlossaryScope::Global, &pair("en", "es"))
            .unwrap()
            .is_empty()
    );
}
