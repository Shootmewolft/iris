#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use iris_app::AppError;
use iris_domain::engine::EngineKind;
use iris_domain::events::DomainEvent;
use iris_domain::ports::TranslationEngine;
use support::{Harness, ScriptedEngine, heading, paragraph, spanish};

const OPENING: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const CHAPTER_START: &str = "Replication means keeping a copy of the same data on several machines that are connected through a network.";
const CHAPTER_END: &str = "A leader accepts every write and sends the change to its followers as part of a replication log.";
const LATER: &str = "Partitioning splits a large dataset into smaller pieces so that each machine stores only a part of it.";

fn book() -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    vec![
        vec![paragraph(OPENING)],
        vec![heading("Replication"), paragraph(CHAPTER_START)],
        vec![paragraph(CHAPTER_END)],
        vec![paragraph(LATER)],
    ]
}

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

async fn reading_first_page() -> (
    Harness,
    Arc<ScriptedEngine>,
    iris_domain::library::DocumentId,
) {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    let id = engine.descriptor().id.clone();
    harness.iris.set_engines(vec![engine.clone()], id).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    (harness, engine, document.id)
}

#[tokio::test]
async fn translating_a_chapter_queues_every_section_in_its_range() {
    let (mut harness, engine, document_id) = reading_first_page().await;
    let queued = harness
        .iris
        .translate_sections(document_id, 1, 2)
        .await
        .unwrap();
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }
    assert_eq!(queued, 3);
    let requested = engine.request_texts();
    assert!(requested.contains(&CHAPTER_START.to_owned()));
    assert!(requested.contains(&CHAPTER_END.to_owned()));
    assert!(!requested.contains(&LATER.to_owned()));
    assert!(
        harness
            .drain()
            .await
            .iter()
            .all(|event| !is_translated(event))
    );
}

#[tokio::test]
async fn translating_a_chapter_skips_blocks_already_translated() {
    let (harness, _engine, document_id) = reading_first_page().await;
    let queued = harness
        .iris
        .translate_sections(document_id, 0, 0)
        .await
        .unwrap();
    assert_eq!(queued, 0);
}

#[tokio::test]
async fn translating_a_chapter_beyond_the_document_fails() {
    let (harness, _engine, document_id) = reading_first_page().await;
    let result = harness.iris.translate_sections(document_id, 2, 9).await;
    assert_eq!(result, Err(AppError::SectionOutOfRange));
}

#[tokio::test]
async fn translating_a_chapter_with_reversed_bounds_fails() {
    let (harness, _engine, document_id) = reading_first_page().await;
    let result = harness.iris.translate_sections(document_id, 2, 1).await;
    assert_eq!(result, Err(AppError::SectionOutOfRange));
}
