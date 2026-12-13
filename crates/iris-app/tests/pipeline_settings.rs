#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use iris_app::background::BackgroundProgress;
use iris_app::{BlockState, SectionProgress};
use iris_domain::document::SkipPolicy;
use iris_domain::engine::EngineKind;
use iris_domain::events::DomainEvent;
use iris_domain::library::{DocumentId, ExtractedBlock};
use iris_domain::ports::{BackgroundStatus, TranslationEngine};
use support::{Harness, ScriptedEngine, code, paragraph, spanish, spanish_of};

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const THIRD: &str = "Reads must scan the whole log unless an index points straight to the most recent value of a key.";
const SNIPPET: &str = "print the greeting for every user";

const TRANSLATE_CODE: SkipPolicy = SkipPolicy {
    code: false,
    formula: true,
    reference: true,
    urls: true,
};

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

fn engine() -> Arc<ScriptedEngine> {
    Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ))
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

fn page_with_code() -> Vec<Vec<ExtractedBlock>> {
    vec![vec![paragraph(FIRST), code(SNIPPET), paragraph(SECOND)]]
}

fn one_paragraph_per_page() -> Vec<Vec<ExtractedBlock>> {
    vec![
        vec![paragraph(FIRST)],
        vec![paragraph(SECOND)],
        vec![paragraph(THIRD)],
    ]
}

#[tokio::test]
async fn code_is_translated_and_counted_when_the_policy_does_not_skip_it() {
    let mut harness = Harness::new(page_with_code(), 0);
    harness.iris.set_skip_policy(TRANSLATE_CODE);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;

    let view = harness.iris.open_section(id, 0).await.unwrap();
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }

    assert_eq!(view.blocks[1].state, BlockState::Queued);
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SNIPPET.to_owned(), SECOND.to_owned()]
    );
    let overview = harness.iris.document_overview(id).await.unwrap();
    assert_eq!(
        overview.sections[0].progress,
        SectionProgress::Known {
            translated: 3,
            translatable: 3
        }
    );
}

#[tokio::test]
async fn code_stays_untranslated_by_default() {
    let mut harness = Harness::new(page_with_code(), 0);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;

    let view = harness.iris.open_section(id, 0).await.unwrap();
    for _ in 0..2 {
        harness.next_event(is_translated).await;
    }

    assert_eq!(view.blocks[1].state, BlockState::Untranslatable);
    assert!(harness.drain().await.iter().all(|e| !is_translated(e)));
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned()]
    );
}

#[tokio::test]
async fn background_translation_follows_the_skip_policy() {
    let mut harness = Harness::new(page_with_code(), 0);
    harness.iris.set_skip_policy(TRANSLATE_CODE);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;

    harness.iris.translate_document(id).await.unwrap();
    let progress = match harness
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
    };

    assert_eq!(
        progress,
        BackgroundProgress {
            document_id: id,
            status: BackgroundStatus::Completed,
            translated: 3,
            total: 3
        }
    );
    assert!(engine.request_texts().contains(&SNIPPET.to_owned()));
}

#[tokio::test]
async fn a_changed_look_ahead_changes_what_the_next_prefetch_enqueues() {
    let mut harness = Harness::new(one_paragraph_per_page(), 0);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;

    harness.iris.set_look_ahead(2);
    harness.iris.open_section(id, 0).await.unwrap();
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }

    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned(), THIRD.to_owned()]
    );
}

#[tokio::test]
async fn a_reduced_look_ahead_stops_prefetching_later_sections() {
    let mut harness = Harness::new(one_paragraph_per_page(), 2);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;

    harness.iris.set_look_ahead(0);
    harness.iris.open_section(id, 0).await.unwrap();
    harness.next_event(is_translated).await;

    assert!(harness.drain().await.iter().all(|e| !is_translated(e)));
    assert_eq!(engine.request_texts(), vec![FIRST.to_owned()]);
}

#[tokio::test]
async fn instructed_retranslation_sends_the_configured_number_of_context_paragraphs() {
    let mut harness = Harness::new(
        vec![vec![paragraph(FIRST), paragraph(SECOND), paragraph(THIRD)]],
        0,
    );
    harness.iris.set_context_paragraphs(2);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;
    let view = harness.iris.open_section(id, 0).await.unwrap();
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }

    harness
        .iris
        .retranslate_with_instruction(id, 0, view.blocks[2].block.id, "formal".to_owned())
        .await
        .unwrap();

    let sent = engine.requests.lock().unwrap().last().cloned().unwrap();
    assert_eq!(sent.text, THIRD);
    assert_eq!(
        sent.context,
        Some(format!("{}\n\n{}", spanish_of(FIRST), spanish_of(SECOND)))
    );
}

#[tokio::test]
async fn instructed_retranslation_sends_no_context_when_none_is_configured() {
    let mut harness = Harness::new(
        vec![vec![paragraph(FIRST), paragraph(SECOND), paragraph(THIRD)]],
        0,
    );
    harness.iris.set_context_paragraphs(0);
    let engine = engine();
    with_engine(&harness, engine.clone()).await;
    let id = open(&harness).await;
    let view = harness.iris.open_section(id, 0).await.unwrap();
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }

    harness
        .iris
        .retranslate_with_instruction(id, 0, view.blocks[2].block.id, "formal".to_owned())
        .await
        .unwrap();

    let sent = engine.requests.lock().unwrap().last().cloned().unwrap();
    assert_eq!(sent.context, None);
}
