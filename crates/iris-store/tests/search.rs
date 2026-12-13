#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, lang, new_document, pair};
use iris_domain::document::{BlockKind, TextHash};
use iris_domain::engine::EngineId;
use iris_domain::glossary::GlossaryHash;
use iris_domain::library::{Block, DocumentId, ExtractedBlock};
use iris_domain::ports::{DocumentRepo, SearchIndex, TranslationRepo};
use iris_domain::search::{MatchSide, SearchCandidate, SearchCoverage, SearchQuery, SearchScope};
use iris_domain::translation::{CacheKey, PromptVersion, StoredTranslation, Timestamp, UserEdit};
use iris_store::SqliteStore;

const VERSION: u32 = 1;
const LIMIT: u32 = 50;

fn paragraph(text: &str) -> ExtractedBlock {
    ExtractedBlock {
        kind: BlockKind::Paragraph,
        text: text.to_owned(),
        rect: None,
        ocr_confidence: None,
    }
}

fn document(fixture: &Fixture, bytes: &[u8]) -> DocumentId {
    fixture
        .store
        .upsert_document(&new_document(bytes, "/a.pdf", 1))
        .unwrap()
        .id
}

fn save(fixture: &Fixture, id: DocumentId, section: u32, texts: &[&str]) -> Vec<Block> {
    let blocks: Vec<ExtractedBlock> = texts.iter().map(|text| paragraph(text)).collect();
    fixture
        .store
        .save_section(id, section, VERSION, &blocks)
        .unwrap()
}

fn translation(source: &str, text: &str) -> StoredTranslation {
    StoredTranslation {
        key: CacheKey {
            text_hash: TextHash::of(source),
            pair: pair("en", "es"),
            engine_id: EngineId::new("iris:test").unwrap(),
            prompt_version: PromptVersion(1),
            glossary_hash: GlossaryHash::empty(),
        },
        text: text.to_owned(),
        tier: None,
        created_at: Timestamp(1),
        duration_ms: 1,
    }
}

fn find(store: &SqliteStore, scope: SearchScope, query: &str) -> Vec<SearchCandidate> {
    store
        .candidates(scope, &SearchQuery::parse(query).unwrap(), LIMIT)
        .unwrap()
}

fn hit(block: &Block, side: MatchSide) -> SearchCandidate {
    SearchCandidate {
        document_id: block.document_id,
        section: block.section,
        block_id: block.id,
        side,
    }
}

#[test]
fn original_text_is_found_ignoring_case_and_accents() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"original");
    let blocks = save(
        &fixture,
        id,
        2,
        &["Café ÍNDICES are fast.", "Nothing here."],
    );

    assert_eq!(
        find(&fixture.store, SearchScope::Document(id), "indices"),
        vec![hit(&blocks[0], MatchSide::Original)]
    );
}

#[test]
fn translations_of_the_document_pair_are_found() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"translated");
    let blocks = save(&fixture, id, 0, &["The log file.", "Another block."]);
    fixture
        .store
        .save_translation(&translation("The log file.", "El fichero de registro."))
        .unwrap();

    assert_eq!(
        find(&fixture.store, SearchScope::Document(id), "fichero"),
        vec![hit(&blocks[0], MatchSide::Translation)]
    );
}

#[test]
fn user_edits_are_found_and_forgotten_when_reverted() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"edited");
    let blocks = save(&fixture, id, 0, &["The log file."]);
    let hash = TextHash::of("The log file.");
    let edit = UserEdit {
        text: "El diario de escritura.".to_owned(),
        edited_at: Timestamp(3),
    };
    fixture
        .store
        .save_user_edit(id, &hash, &lang("es"), &edit)
        .unwrap();

    assert_eq!(
        find(&fixture.store, SearchScope::Document(id), "diario"),
        vec![hit(&blocks[0], MatchSide::Translation)]
    );

    fixture
        .store
        .delete_user_edit(id, &hash, &lang("es"))
        .unwrap();

    assert!(find(&fixture.store, SearchScope::Document(id), "diario").is_empty());
}

#[test]
fn re_extracting_a_section_replaces_its_index() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"reextract");
    save(&fixture, id, 0, &["An old sentence."]);
    let fresh = save(&fixture, id, 0, &["A new sentence."]);

    assert!(find(&fixture.store, SearchScope::Document(id), "old").is_empty());
    assert_eq!(
        find(&fixture.store, SearchScope::Document(id), "new sentence"),
        vec![hit(&fresh[0], MatchSide::Original)]
    );
}

#[test]
fn library_scope_spans_documents_and_document_scope_does_not() {
    let fixture = Fixture::new();
    let first = document(&fixture, b"first");
    let second = document(&fixture, b"second");
    let in_first = save(&fixture, first, 0, &["Compaction keeps keys."]);
    let in_second = save(&fixture, second, 1, &["Compaction drops keys."]);

    assert_eq!(
        find(&fixture.store, SearchScope::Library, "compaction"),
        vec![
            hit(&in_first[0], MatchSide::Original),
            hit(&in_second[0], MatchSide::Original)
        ]
    );
    assert_eq!(
        find(&fixture.store, SearchScope::Document(second), "compaction"),
        vec![hit(&in_second[0], MatchSide::Original)]
    );
}

#[test]
fn table_blocks_are_not_indexed() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"table");
    fixture
        .store
        .save_section(
            id,
            0,
            VERSION,
            &[ExtractedBlock {
                kind: BlockKind::Table,
                text: "{\"rows\":[[\"index\"]]}".to_owned(),
                rect: None,
                ocr_confidence: None,
            }],
        )
        .unwrap();

    assert!(find(&fixture.store, SearchScope::Document(id), "index").is_empty());
}

#[test]
fn coverage_counts_extracted_sections_of_the_scope() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"coverage");
    save(&fixture, id, 0, &["One."]);
    save(&fixture, id, 3, &["Two."]);

    assert_eq!(
        fixture
            .store
            .coverage(SearchScope::Document(id), VERSION)
            .unwrap(),
        SearchCoverage {
            indexed_sections: 2,
            total_sections: 12
        }
    );
}

#[test]
fn blocks_saved_before_the_index_existed_are_backfilled_on_open() {
    let fixture = Fixture::new();
    let id = document(&fixture, b"backfill");
    let blocks = save(&fixture, id, 0, &["Legacy paragraph about indexes."]);
    {
        let connection = rusqlite::Connection::open(fixture.db_path()).unwrap();
        connection.execute("DELETE FROM block_search", []).unwrap();
        connection
            .execute("UPDATE search_state SET backfilled = 0", [])
            .unwrap();
    }

    let reopened = SqliteStore::open(&fixture.db_path()).unwrap();

    assert_eq!(
        find(&reopened, SearchScope::Document(id), "indexes"),
        vec![hit(&blocks[0], MatchSide::Original)]
    );
}
