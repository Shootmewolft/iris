#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use iris_app::AppError;
use iris_domain::document::TextHash;
use iris_domain::engine::EngineId;
use iris_domain::glossary::GlossaryHash;
use iris_domain::library::{DocumentId, ExtractedBlock};
use iris_domain::ports::{StoreError, TranslationRepo};
use iris_domain::search::{MatchSide, SearchCoverage, SearchScope};
use iris_domain::translation::{CacheKey, PromptVersion, StoredTranslation, Timestamp};
use support::{Harness, en_es, paragraph};

const STORAGE: &str = "A storage engine keeps an Index of every key on disk.";
const LOG: &str = "Every write is appended to the end of a log file.";
const LATE: &str = "Compaction merges segments in the background.";
const STORAGE_EDIT: &str = "Un motor de almacenamiento mantiene un índice de cada clave.";

fn book() -> Vec<Vec<ExtractedBlock>> {
    vec![
        vec![paragraph(STORAGE), paragraph(LOG)],
        vec![paragraph(LOG)],
        vec![paragraph(LOG)],
        vec![paragraph(LOG)],
        vec![paragraph(LATE)],
    ]
}

async fn opened(harness: &Harness) -> DocumentId {
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    document.id
}

#[tokio::test]
async fn original_text_matches_ignoring_case_and_accents_with_a_marked_snippet() {
    let harness = Harness::new(book(), 0);
    let id = opened(&harness).await;

    let results = harness
        .iris
        .search(SearchScope::Document(id), "ÍNDEX")
        .await
        .unwrap();

    assert_eq!(results.hits.len(), 1);
    let hit = &results.hits[0];
    assert_eq!(hit.section, 0);
    assert_eq!(hit.side, MatchSide::Original);
    assert_eq!(hit.snippet.matched, "Index");
    assert_eq!(hit.snippet.before, "A storage engine keeps an ");
    assert!(!hit.snippet.clipped_start);
}

#[tokio::test]
async fn current_translation_matches_and_is_marked_as_translation() {
    let harness = Harness::new(book(), 0);
    let id = opened(&harness).await;
    let block = harness.iris.open_section(id, 0).await.unwrap().blocks[0]
        .block
        .id;
    harness
        .iris
        .edit_block(id, 0, block, STORAGE_EDIT.to_owned())
        .await
        .unwrap();

    let results = harness
        .iris
        .search(SearchScope::Document(id), "indice")
        .await
        .unwrap();

    assert_eq!(results.hits.len(), 1);
    assert_eq!(results.hits[0].block_id, block);
    assert_eq!(results.hits[0].side, MatchSide::Translation);
    assert_eq!(results.hits[0].snippet.matched, "índice");
}

#[tokio::test]
async fn translation_that_is_not_shown_does_not_match() {
    let harness = Harness::new(book(), 0);
    let id = opened(&harness).await;
    let block = harness.iris.open_section(id, 0).await.unwrap().blocks[0]
        .block
        .id;
    harness
        .store
        .save_translation(&StoredTranslation {
            key: CacheKey {
                text_hash: TextHash::of(STORAGE),
                pair: en_es(),
                engine_id: EngineId::new("iris:old").unwrap(),
                prompt_version: PromptVersion(1),
                glossary_hash: GlossaryHash::empty(),
            },
            text: "Un motor antiguo con un catálogo de claves.".to_owned(),
            tier: None,
            created_at: Timestamp(1),
            duration_ms: 1,
        })
        .unwrap();
    harness
        .iris
        .edit_block(id, 0, block, STORAGE_EDIT.to_owned())
        .await
        .unwrap();

    let results = harness
        .iris
        .search(SearchScope::Document(id), "catalogo")
        .await
        .unwrap();

    assert!(results.hits.is_empty());
}

#[tokio::test]
async fn pages_not_yet_extracted_are_not_searchable_and_coverage_says_so() {
    let harness = Harness::new(book(), 0);
    let id = opened(&harness).await;

    let results = harness
        .iris
        .search(SearchScope::Document(id), "compaction")
        .await
        .unwrap();

    assert!(results.hits.is_empty());
    assert_eq!(
        results.coverage,
        SearchCoverage {
            indexed_sections: 3,
            total_sections: 5
        }
    );

    harness.iris.open_section(id, 4).await.unwrap();
    let after = harness
        .iris
        .search(SearchScope::Document(id), "compaction")
        .await
        .unwrap();
    assert_eq!(after.hits.len(), 1);
    assert_eq!(after.hits[0].section, 4);
}

#[tokio::test]
async fn library_scope_returns_hits_from_every_document() {
    let harness = Harness::new(book(), 0);
    let first = opened(&harness).await;
    let second = harness
        .iris
        .open_document(PathBuf::from("/books/other.pdf"), None)
        .await
        .unwrap()
        .id;

    let results = harness
        .iris
        .search(SearchScope::Library, "storage engine")
        .await
        .unwrap();

    let documents: Vec<DocumentId> = results.hits.iter().map(|hit| hit.document.id).collect();
    assert_eq!(documents, vec![first, second]);
}

#[tokio::test]
async fn query_too_short_returns_no_hits() {
    let harness = Harness::new(book(), 0);
    let id = opened(&harness).await;

    let results = harness
        .iris
        .search(SearchScope::Document(id), " e ")
        .await
        .unwrap();

    assert!(results.hits.is_empty());
    assert_eq!(results.coverage.total_sections, 5);
}

#[tokio::test]
async fn searching_an_unknown_document_fails() {
    let harness = Harness::new(book(), 0);

    assert_eq!(
        harness
            .iris
            .search(SearchScope::Document(DocumentId(9)), "log")
            .await,
        Err(AppError::Store(StoreError::NotFound))
    );
}
