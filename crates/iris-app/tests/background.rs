#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use iris_app::background::BackgroundProgress;
use iris_domain::engine::{EngineKind, Tier};
use iris_domain::events::DomainEvent;
use iris_domain::library::{DocumentId, ExtractedBlock};
use iris_domain::ports::{BackgroundStatus, TranslationEngine};
use support::{EVENT_TIMEOUT, Harness, ScriptedEngine, code, paragraph, spanish};
use tokio::sync::Semaphore;

const PAGES: [[&str; 2]; 3] = [
    [
        "A storage engine keeps data on disk and answers queries quickly after restarts.",
        "Every write is appended to the end of a log file, which keeps writes fast.",
    ],
    [
        "Reads must scan the whole log unless an index points to the latest value.",
        "An index is an additional structure derived from the primary data on disk.",
    ],
    [
        "Compaction throws away duplicate keys and keeps only the most recent update.",
        "Segments are merged in the background while reads continue to be served.",
    ],
];
const POLL: Duration = Duration::from_millis(5);

fn book() -> Vec<Vec<ExtractedBlock>> {
    PAGES
        .iter()
        .map(|page| {
            let mut blocks: Vec<ExtractedBlock> = page.iter().map(|text| paragraph(text)).collect();
            blocks.push(code("db_set 42 value"));
            blocks
        })
        .collect()
}

fn engine() -> Arc<ScriptedEngine> {
    Arc::new(ScriptedEngine::new(
        "iris:test",
        EngineKind::Sidecar,
        Some(Tier::Medium),
        spanish,
    ))
}

fn gated(gate: Arc<Semaphore>) -> Arc<ScriptedEngine> {
    Arc::new(
        ScriptedEngine::new(
            "iris:test",
            EngineKind::Sidecar,
            Some(Tier::Medium),
            spanish,
        )
        .gated(gate),
    )
}

async fn with_engine(harness: &Harness, engine: Arc<ScriptedEngine>) {
    let id = engine.descriptor().id.clone();
    harness.iris.set_engines(vec![engine], id).await;
}

async fn open(harness: &Harness) -> DocumentId {
    harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap()
        .id
}

async fn completed(harness: &mut Harness) -> BackgroundProgress {
    match harness
        .next_event(|event| {
            matches!(
                event,
                DomainEvent::BackgroundProgress {
                    status: BackgroundStatus::Completed,
                    ..
                }
            )
        })
        .await
    {
        DomainEvent::BackgroundProgress {
            document_id,
            status,
            translated,
            total,
        } => BackgroundProgress {
            document_id,
            status,
            translated,
            total,
        },
        _ => unreachable!(),
    }
}

async fn wait_for_requests(engine: &ScriptedEngine, count: usize) {
    tokio::time::timeout(EVENT_TIMEOUT, async {
        while engine.request_texts().len() < count {
            tokio::time::sleep(POLL).await;
        }
    })
    .await
    .unwrap();
}

fn sent_counts(engine: &ScriptedEngine) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for text in engine.request_texts() {
        *counts.entry(text).or_insert(0) += 1;
    }
    counts
}

#[tokio::test]
async fn whole_document_is_translated_and_cached_blocks_are_not_sent_again() {
    let mut harness = Harness::new(book(), 0);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;
    harness.iris.open_section(id, 0).await.unwrap();
    wait_for_requests(&engine, 2).await;
    harness.drain().await;

    harness.iris.translate_document(id).await.unwrap();
    let progress = completed(&mut harness).await;

    assert_eq!(
        progress,
        BackgroundProgress {
            document_id: id,
            status: BackgroundStatus::Completed,
            translated: 6,
            total: 6
        }
    );
    let counts = sent_counts(&engine);
    assert_eq!(counts.len(), 6);
    assert!(counts.values().all(|sent| *sent == 1));
    assert_eq!(
        harness.iris.background_progress(id).await.unwrap(),
        Some(progress)
    );
}

#[tokio::test]
async fn visible_page_is_served_before_pending_background_jobs() {
    let harness = Harness::new(book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    let engine = gated(gate.clone());
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;

    harness.iris.translate_document(id).await.unwrap();
    wait_for_requests(&engine, 1).await;
    harness.iris.open_section(id, 2).await.unwrap();
    gate.add_permits(PAGES.len() * PAGES[0].len());
    wait_for_requests(&engine, 6).await;

    let sent = engine.request_texts();
    assert_eq!(sent[0], PAGES[0][0]);
    assert_eq!(sent[1..3], [PAGES[2][0], PAGES[2][1]]);
    assert!(sent_counts(&engine).values().all(|count| *count == 1));
}

#[tokio::test]
async fn pausing_stops_pending_background_work_and_is_remembered() {
    let mut harness = Harness::new(book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    let engine = gated(gate.clone());
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;
    harness.iris.translate_document(id).await.unwrap();
    wait_for_requests(&engine, 1).await;

    let paused = harness.iris.pause_background(id).await.unwrap();
    gate.add_permits(PAGES.len() * PAGES[0].len());
    harness.drain().await;

    assert_eq!(paused.status, BackgroundStatus::Paused);
    assert_eq!(engine.request_texts().len(), 1);
    assert_eq!(
        harness
            .iris
            .background_progress(id)
            .await
            .unwrap()
            .map(|progress| progress.status),
        Some(BackgroundStatus::Paused)
    );
    assert_eq!(harness.iris.resume_background_requests().await.unwrap(), 0);
}

#[tokio::test]
async fn running_request_resumes_after_restart() {
    let harness = Harness::new(book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    let stuck = gated(gate);
    with_engine(&harness, stuck.clone()).await;
    let id = open(&harness).await;
    harness.iris.translate_document(id).await.unwrap();
    wait_for_requests(&stuck, 1).await;

    let mut restarted = harness.restart();
    let engine = engine();
    with_engine(&restarted, engine.clone()).await;
    let resumed = restarted.iris.resume_background_requests().await.unwrap();
    let progress = completed(&mut restarted).await;

    assert_eq!(resumed, 1);
    assert_eq!(progress.translated, 6);
    assert_eq!(progress.total, 6);
    assert_eq!(engine.request_texts().len(), 6);
}

#[tokio::test]
async fn documents_without_a_request_have_no_background_progress() {
    let harness = Harness::new(book(), 0);
    let id = open(&harness).await;

    assert_eq!(harness.iris.background_progress(id).await.unwrap(), None);
    assert!(harness.iris.background_overview().await.unwrap().is_empty());
}

#[tokio::test]
async fn opening_a_page_keeps_its_previous_behavior_while_a_background_run_is_active() {
    let harness = Harness::new(book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    let engine = gated(gate);
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;
    harness.iris.translate_document(id).await.unwrap();

    let view = harness.iris.open_section(id, 1).await.unwrap();

    assert_eq!(view.section, 1);
    assert_eq!(view.blocks.len(), 3);
    assert_eq!(view.blocks[0].block.text, PAGES[1][0]);
}
