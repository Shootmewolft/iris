#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::fs;

use iris_domain::document::ContentHasher;
use iris_domain::library::{DocumentFormat, DocumentPassword, SectionKind};
use iris_domain::ports::{DocumentSource, SourceError};
use iris_pdf::EXTRACTOR_VERSION;

const FIXTURE_PAGES: u32 = 3;
const ENCRYPTED_FIXTURE: &str = "encrypted.pdf";
const MISSING_FIXTURE: &str = "does-not-exist.pdf";

#[test]
fn extractor_version_is_the_published_constant() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(source.extractor_version(), EXTRACTOR_VERSION);
    assert_eq!(EXTRACTOR_VERSION, 2);
}

#[test]
fn probe_reports_pages_format_and_content_hash() {
    let Some(source) = common::source() else {
        return;
    };
    let path = common::phase0_pdf("prose");
    let info = source.probe(&path, None).unwrap();
    let mut hasher = ContentHasher::new();
    hasher.update(&fs::read(&path).unwrap());
    assert_eq!(info.content_hash, hasher.finish());
    assert_eq!(info.format, DocumentFormat::Pdf);
    assert_eq!(info.section_kind, SectionKind::Page);
    assert_eq!(info.section_count, FIXTURE_PAGES);
    assert_eq!(info.title, None);
}

#[test]
fn section_past_the_last_page_is_out_of_range() {
    let Some(source) = common::source() else {
        return;
    };
    let result = source.extract_section(&common::phase0_pdf("prose"), FIXTURE_PAGES, None);
    assert_eq!(result, Err(SourceError::SectionOutOfRange));
}

#[test]
fn missing_file_is_not_found() {
    let Some(source) = common::source() else {
        return;
    };
    let path = common::crate_fixture(MISSING_FIXTURE);
    assert_eq!(source.probe(&path, None), Err(SourceError::NotFound));
    assert_eq!(
        source.extract_section(&path, 0, None),
        Err(SourceError::NotFound)
    );
}

#[test]
fn password_protected_pdf_is_encrypted() {
    let Some(source) = common::source() else {
        return;
    };
    let path = common::crate_fixture(ENCRYPTED_FIXTURE);
    assert_eq!(source.probe(&path, None), Err(SourceError::Encrypted));
    assert_eq!(
        source.extract_section(&path, 0, None),
        Err(SourceError::Encrypted)
    );
}

#[test]
fn non_pdf_file_is_unreadable() {
    let Some(source) = common::source() else {
        return;
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert_eq!(source.probe(&path, None), Err(SourceError::Unreadable));
}

#[test]
fn extraction_is_deterministic() {
    let Some(source) = common::source() else {
        return;
    };
    for doc in common::FIXTURE_DOCS {
        assert_eq!(
            common::extract_document(&source, doc),
            common::extract_document(&source, doc)
        );
    }
}

const LOCKED_PASSWORD: &str = "iris-fixture";

fn locked_pdf() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/encrypted/prose-locked.pdf")
}

#[test]
fn correct_password_opens_an_encrypted_pdf() {
    let Some(source) = common::source() else {
        return;
    };
    let password = DocumentPassword::new(LOCKED_PASSWORD.to_owned());
    let info = source.probe(&locked_pdf(), Some(&password)).unwrap();
    assert_eq!(info.section_count, FIXTURE_PAGES);
    let blocks = source
        .extract_section(&locked_pdf(), 0, Some(&password))
        .unwrap();
    assert!(!blocks.is_empty());
}

#[test]
fn wrong_password_is_rejected() {
    let Some(source) = common::source() else {
        return;
    };
    let password = DocumentPassword::new("not-it".to_owned());
    assert_eq!(
        source.probe(&locked_pdf(), Some(&password)),
        Err(SourceError::WrongPassword)
    );
    assert_eq!(
        source.extract_section(&locked_pdf(), 0, Some(&password)),
        Err(SourceError::WrongPassword)
    );
}

#[test]
fn encrypted_pdf_without_password_asks_for_one() {
    let Some(source) = common::source() else {
        return;
    };
    assert_eq!(
        source.probe(&locked_pdf(), None),
        Err(SourceError::Encrypted)
    );
}
