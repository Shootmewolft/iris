#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]

use std::path::PathBuf;

use iris_domain::document::{ContentHash, ContentHasher};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::library::{DocumentFormat, DocumentInfo, NewDocument, SectionKind};
use iris_domain::translation::Timestamp;
use iris_store::SqliteStore;
use tempfile::TempDir;

pub const DB_FILE: &str = "library.db";

pub struct Fixture {
    pub dir: TempDir,
    pub store: SqliteStore,
}

impl Fixture {
    pub fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let store = SqliteStore::open(&dir.path().join(DB_FILE)).unwrap();
        Self { dir, store }
    }

    pub fn db_path(&self) -> PathBuf {
        self.dir.path().join(DB_FILE)
    }
}

pub fn lang(code: &str) -> LanguageCode {
    LanguageCode::parse(code).unwrap()
}

pub fn pair(source: &str, target: &str) -> LanguagePair {
    LanguagePair::new(lang(source), lang(target))
}

pub fn content_hash(bytes: &[u8]) -> ContentHash {
    let mut hasher = ContentHasher::new();
    hasher.update(bytes);
    hasher.finish()
}

pub fn new_document(bytes: &[u8], path: &str, opened_at: i64) -> NewDocument {
    NewDocument {
        info: DocumentInfo {
            content_hash: content_hash(bytes),
            format: DocumentFormat::Pdf,
            title: Some(String::from("A Title")),
            section_kind: SectionKind::Page,
            section_count: 12,
        },
        path: PathBuf::from(path),
        source_lang: Some(lang("en")),
        target_lang: lang("es"),
        opened_at: Timestamp(opened_at),
    }
}
