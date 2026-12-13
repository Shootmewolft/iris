#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use iris_app::{AppError, BlockState};
use iris_domain::engine::EngineKind;
use iris_domain::events::DomainEvent;
use iris_domain::library::ExtractedBlock;
use iris_domain::ports::{StoreError, TranslationEngine};
use support::{Harness, ScriptedEngine, paragraph, spanish};
use tokio::sync::Semaphore;

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const ENGINE: &str = "external:lmstudio:hy";
const TRANSLATED_PARAGRAPHS: usize = 2;
const GATE_PERMITS: usize = 8;

fn book() -> Vec<Vec<ExtractedBlock>> {
    vec![vec![paragraph(FIRST), paragraph(SECOND)]]
}

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

async fn engine(harness: &Harness, engine: ScriptedEngine) -> Arc<ScriptedEngine> {
    let engine = Arc::new(engine);
    harness
        .iris
        .set_engines(vec![engine.clone()], engine.descriptor().id.clone())
        .await;
    engine
}

#[tokio::test]
async fn retranslating_a_document_forgets_its_translations_and_translates_it_again() {
    let mut harness = Harness::new(book(), 0);
    let engine = engine(
        &harness,
        ScriptedEngine::new(ENGINE, EngineKind::External, None, spanish),
    )
    .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    assert_eq!(harness.store.translation_count(), TRANSLATED_PARAGRAPHS);

    harness.iris.retranslate_document(document.id).unwrap();

    assert_eq!(harness.store.translation_count(), 0);
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    assert!(
        view.blocks
            .iter()
            .all(|block| block.state == BlockState::Queued)
    );
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    assert_eq!(harness.store.translation_count(), TRANSLATED_PARAGRAPHS);
    assert_eq!(engine.request_texts().len(), TRANSLATED_PARAGRAPHS * 2);
}

#[tokio::test]
async fn deleting_a_document_removes_it_from_the_library() {
    let harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();

    harness.iris.delete_document(document.id).unwrap();

    assert!(harness.iris.library().unwrap().is_empty());
    assert_eq!(
        harness.iris.open_section(document.id, 0).await.err(),
        Some(AppError::Store(StoreError::NotFound))
    );
}

#[tokio::test]
async fn deleting_a_document_drops_the_work_queued_for_it() {
    let mut harness = Harness::new(book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    engine(
        &harness,
        ScriptedEngine::new(ENGINE, EngineKind::External, None, spanish).gated(gate.clone()),
    )
    .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness
        .next_event(|event| matches!(event, DomainEvent::BlockTranslating { .. }))
        .await;

    harness.iris.delete_document(document.id).unwrap();
    gate.add_permits(GATE_PERMITS);

    assert!(!harness.drain().await.iter().any(is_translated));
    assert_eq!(harness.store.translation_count(), 0);
}

const BOOK_PAGES: usize = 4;

fn long_book() -> Vec<Vec<ExtractedBlock>> {
    (0..BOOK_PAGES)
        .map(|page| {
            vec![
                paragraph(&format!(
                    "Page {page} explains how a storage engine keeps data on disk and answers queries quickly."
                )),
                paragraph(&format!(
                    "Page {page} adds that every write is appended to a log file, which keeps recovery simple."
                )),
            ]
        })
        .collect()
}

#[tokio::test]
async fn deleting_a_document_stops_its_background_translation() {
    let mut harness = Harness::new(long_book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    engine(
        &harness,
        ScriptedEngine::new(ENGINE, EngineKind::External, None, spanish).gated(gate.clone()),
    )
    .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.translate_document(document.id).await.unwrap();
    harness
        .next_event(|event| matches!(event, DomainEvent::BlockTranslating { .. }))
        .await;
    let extractions = harness.source.extractions.load(Ordering::SeqCst);

    harness.iris.delete_document(document.id).unwrap();
    gate.add_permits(GATE_PERMITS);

    assert!(!harness.drain().await.iter().any(is_translated));
    assert_eq!(
        harness.source.extractions.load(Ordering::SeqCst),
        extractions
    );
}

#[tokio::test]
async fn a_document_opened_after_a_delete_is_not_translated_by_the_old_feeder() {
    let mut harness = Harness::new(long_book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    engine(
        &harness,
        ScriptedEngine::new(ENGINE, EngineKind::External, None, spanish).gated(gate.clone()),
    )
    .await;
    let deleted = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.translate_document(deleted.id).await.unwrap();
    harness
        .next_event(|event| matches!(event, DomainEvent::BlockTranslating { .. }))
        .await;

    harness.iris.delete_document(deleted.id).unwrap();
    let reopened = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    gate.add_permits(GATE_PERMITS);

    assert!(!harness.drain().await.iter().any(is_translated));
    assert_eq!(
        harness.iris.background_progress(reopened.id).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn retranslating_starts_the_background_progress_over() {
    let mut harness = Harness::new(book(), 0);
    engine(
        &harness,
        ScriptedEngine::new(ENGINE, EngineKind::External, None, spanish),
    )
    .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.translate_document(document.id).await.unwrap();
    harness
        .next_event(|event| {
            matches!(
                event,
                DomainEvent::BackgroundProgress {
                    status: iris_domain::ports::BackgroundStatus::Completed,
                    ..
                }
            )
        })
        .await;

    harness.iris.retranslate_document(document.id).unwrap();

    let progress = harness.iris.background_progress(document.id).await.unwrap();
    assert!(progress.is_none_or(|progress| progress.translated == 0));
}
