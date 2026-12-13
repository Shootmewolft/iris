#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iris_app::notes::{DraftTarget, NoteDraft};
use iris_app::{AppError, BlockState, SectionOverview, SectionProgress};
use iris_domain::engine::{EngineId, EngineKind, Tier};
use iris_domain::events::{DomainEvent, FailureReason};
use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::library::DocumentPassword;
use iris_domain::ports::{
    EngineError, GlossaryRepo, GlossaryScope, SourceError, TranslationEngine,
};
use iris_domain::translation::{Display, PromptVersion, Provenance, Timestamp};
use support::{
    Harness, ScriptedEngine, code, en_es, heading, lang, paragraph, spanish, spanish_of,
};
use tokio::sync::Semaphore;

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const THIRD: &str = "Reads must scan the whole log unless an index points straight to the most recent value of a key.";

fn book() -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    vec![
        vec![
            paragraph(FIRST),
            code("db_set 42 '{\"name\":\"London\"}'"),
            paragraph(SECOND),
        ],
        vec![paragraph(THIRD)],
        vec![paragraph(
            "Compaction throws away duplicate keys in the log and keeps only the most recent update for each key.",
        )],
    ]
}

fn translated_text(event: &DomainEvent) -> Option<String> {
    match event {
        DomainEvent::BlockTranslated {
            display: Display::Translated { text, .. },
            ..
        } => Some(text.clone()),
        _ => None,
    }
}

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

async fn with_engine(harness: &Harness, engine: Arc<ScriptedEngine>) {
    let id = engine.descriptor().id.clone();
    harness.iris.set_engines(vec![engine], id).await;
}

#[tokio::test]
async fn opening_a_document_detects_language_and_reopening_keeps_identity() {
    let harness = Harness::new(book(), 0);
    let first = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let again = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    assert_eq!(first.id, again.id);
    assert_eq!(first.source_lang, Some(lang("en")));
    assert_eq!(first.target_lang, lang("es"));
    assert_eq!(harness.iris.library().unwrap().len(), 1);
}

#[tokio::test]
async fn visible_section_is_translated_and_persisted() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    let states: Vec<BlockState> = view.blocks.iter().map(|b| b.state).collect();
    assert_eq!(
        states,
        vec![
            BlockState::Queued,
            BlockState::Untranslatable,
            BlockState::Queued
        ]
    );
    let first = translated_text(&harness.next_event(is_translated).await).unwrap();
    let second = translated_text(&harness.next_event(is_translated).await).unwrap();
    assert_eq!(first, spanish_of(FIRST));
    assert_eq!(second, spanish_of(SECOND));
    assert_eq!(harness.store.translation_count(), 2);
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned()]
    );
}

#[tokio::test]
async fn previous_translated_paragraph_is_sent_as_context() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let requests = engine.requests.lock().unwrap().clone();
    assert_eq!(requests[0].context, None);
    assert_eq!(requests[1].context, Some(spanish_of(FIRST)));
}

#[tokio::test]
async fn headings_are_not_sent_as_context() {
    let mut harness = Harness::new(vec![vec![heading("Chapter One"), paragraph(FIRST)]], 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let requests = engine.requests.lock().unwrap().clone();
    let paragraph_request = requests
        .iter()
        .find(|request| request.text == FIRST)
        .unwrap();
    assert_eq!(paragraph_request.context, None);
}

#[tokio::test]
async fn retry_drops_context_when_the_engine_echoes_it() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        |request| match &request.context {
            Some(context) => Ok(context.chars().take(12).collect()),
            None => spanish(request),
        },
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    let second = harness
        .next_event(|event| {
            is_translated(event) || matches!(event, DomainEvent::BlockFailed { .. })
        })
        .await;
    assert!(is_translated(&second));
    let contexts: Vec<_> = engine
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.text == SECOND)
        .map(|request| request.context.is_some())
        .collect();
    assert_eq!(contexts, vec![true, false]);
}

fn engine_down(online: &Arc<AtomicBool>) -> Arc<ScriptedEngine> {
    let reachable = online.clone();
    Arc::new(
        ScriptedEngine::new(
            "external:lmstudio:hy",
            EngineKind::External,
            None,
            move |request| {
                if reachable.load(Ordering::SeqCst) {
                    spanish(request)
                } else {
                    Err(EngineError::Unavailable)
                }
            },
        )
        .reachable_while(online.clone()),
    )
}

fn is_failed(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockFailed { .. })
}

#[tokio::test]
async fn paragraphs_resume_on_their_own_when_the_engine_comes_back() {
    let mut harness = Harness::new(book(), 0);
    let online = Arc::new(AtomicBool::new(false));
    with_engine(&harness, engine_down(&online)).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    for _ in 0..2 {
        let failed = harness.next_event(is_failed).await;
        assert!(matches!(
            failed,
            DomainEvent::BlockFailed {
                reason: FailureReason::EngineUnavailable,
                ..
            }
        ));
    }
    online.store(true, Ordering::SeqCst);
    harness
        .next_event(|event| matches!(event, DomainEvent::BlockQueued { .. }))
        .await;
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    assert_eq!(harness.store.translation_count(), 2);
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    assert!(
        view.blocks
            .iter()
            .all(|block| !matches!(block.state, BlockState::Failed(_)))
    );
}

#[tokio::test]
async fn invalid_output_is_not_retried_on_its_own() {
    let mut harness = Harness::new(vec![vec![paragraph(FIRST)]], 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        |_| Ok(String::new()),
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_failed).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(engine.request_texts().len(), 2);
}

#[tokio::test]
async fn cached_translations_are_shown_without_calling_the_engine_again() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let extractions = harness.source.extractions.load(Ordering::SeqCst);
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    assert_eq!(
        view.blocks[0].display,
        Display::Translated {
            text: spanish_of(FIRST),
            engine: EngineId::new("external:lmstudio:hy").unwrap()
        }
    );
    assert_eq!(view.blocks[0].state, BlockState::Done);
    assert!(harness.drain().await.iter().all(|e| !is_translated(e)));
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned()]
    );
    assert_eq!(
        harness.source.extractions.load(Ordering::SeqCst),
        extractions
    );
}

#[tokio::test]
async fn sections_ahead_are_translated_after_the_visible_one() {
    let mut harness = Harness::new(book(), 1);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned(), THIRD.to_owned()]
    );
    assert_eq!(harness.store.translation_count(), 3);
}

#[tokio::test]
async fn reading_position_is_saved_when_a_section_opens() {
    let harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 2).await.unwrap();
    assert_eq!(harness.iris.library().unwrap()[0].last_section, 2);
}

#[tokio::test]
async fn opening_a_section_out_of_range_fails() {
    let harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    assert!(matches!(
        harness.iris.open_section(document.id, 9).await,
        Err(AppError::SectionOutOfRange)
    ));
}

#[tokio::test]
async fn failing_engine_falls_back_to_the_sidecar() {
    let mut harness = Harness::new(book(), 0);
    let external = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        |_| Err(EngineError::Unavailable),
    ));
    let sidecar = Arc::new(ScriptedEngine::new(
        "iris:hy-mt2-1.8b",
        EngineKind::Sidecar,
        Some(Tier::Medium),
        spanish,
    ));
    harness
        .iris
        .set_engines(
            vec![external.clone(), sidecar.clone()],
            EngineId::new("external:lmstudio:hy").unwrap(),
        )
        .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    let switched = harness
        .next_event(|e| matches!(e, DomainEvent::EngineSwitched { .. }))
        .await;
    assert_eq!(
        switched,
        DomainEvent::EngineSwitched {
            from: EngineId::new("external:lmstudio:hy").unwrap(),
            to: EngineId::new("iris:hy-mt2-1.8b").unwrap()
        }
    );
    let event = harness.next_event(is_translated).await;
    assert!(
        matches!(event, DomainEvent::BlockTranslated { display: Display::Translated { engine, .. }, .. } if engine == EngineId::new("iris:hy-mt2-1.8b").unwrap())
    );
}

#[tokio::test]
async fn without_any_working_engine_blocks_fail_as_unavailable() {
    let mut harness = Harness::new(book(), 0);
    let external = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        |_| Err(EngineError::Unavailable),
    ));
    with_engine(&harness, external).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    let failed = harness
        .next_event(|e| matches!(e, DomainEvent::BlockFailed { .. }))
        .await;
    assert!(matches!(
        failed,
        DomainEvent::BlockFailed {
            reason: FailureReason::EngineUnavailable,
            ..
        }
    ));
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    assert_eq!(view.blocks[0].display, Display::Source);
}

#[tokio::test]
async fn implausible_output_is_retried_once_then_fails() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        |_| Ok(String::new()),
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    let failed = harness
        .next_event(|e| matches!(e, DomainEvent::BlockFailed { .. }))
        .await;
    assert!(matches!(
        failed,
        DomainEvent::BlockFailed {
            reason: FailureReason::InvalidOutput,
            ..
        }
    ));
    assert_eq!(
        engine.request_texts()[..2],
        [FIRST.to_owned(), FIRST.to_owned()]
    );
    assert_eq!(harness.store.translation_count(), 0);
}

#[tokio::test]
async fn jumping_away_cancels_work_that_no_longer_matters() {
    let mut harness = Harness::new(book(), 0);
    let gate = Arc::new(Semaphore::new(0));
    let engine = Arc::new(
        ScriptedEngine::new("external:lmstudio:hy", EngineKind::External, None, spanish)
            .gated(gate.clone()),
    );
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness
        .next_event(|e| matches!(e, DomainEvent::BlockTranslating { .. }))
        .await;
    harness.iris.open_section(document.id, 2).await.unwrap();
    gate.add_permits(10);
    let translated = translated_text(&harness.next_event(is_translated).await).unwrap();
    assert_eq!(translated, spanish_of("Compaction"));
    harness.drain().await;
    assert!(!engine.request_texts().contains(&SECOND.to_owned()));
}

#[tokio::test]
async fn user_edit_wins_and_survives_retranslation() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let block_id = view.blocks[0].block.id;
    let edited = harness
        .iris
        .edit_block(document.id, 0, block_id, "Mi propia versión.".to_owned())
        .await
        .unwrap();
    assert_eq!(
        edited.display,
        Display::UserEdit {
            text: "Mi propia versión.".to_owned()
        }
    );
    harness
        .iris
        .retranslate(document.id, 0, block_id)
        .await
        .unwrap();
    let event = harness.next_event(is_translated).await;
    assert!(matches!(
        event,
        DomainEvent::BlockTranslated {
            display: Display::UserEdit { .. },
            ..
        }
    ));
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    assert_eq!(
        view.blocks[0].display,
        Display::UserEdit {
            text: "Mi propia versión.".to_owned()
        }
    );
}

#[tokio::test]
async fn retranslate_asks_the_engine_again() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    harness
        .iris
        .retranslate(document.id, 0, view.blocks[0].block.id)
        .await
        .unwrap();
    harness.next_event(is_translated).await;
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned(), FIRST.to_owned()]
    );
}

#[tokio::test]
async fn only_glossary_terms_present_in_the_paragraph_reach_the_engine() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let store = harness.store.clone();
    store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &GlossaryTerm::new("log", Rendering::Translate("bitácora".to_owned())).unwrap(),
        )
        .unwrap();
    store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &GlossaryTerm::new("throughput", Rendering::KeepOriginal).unwrap(),
        )
        .unwrap();
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    store
        .save_term(
            GlossaryScope::Document(document.id),
            &en_es(),
            &GlossaryTerm::new("log", Rendering::Translate("registro".to_owned())).unwrap(),
        )
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let requests = engine.requests.lock().unwrap().clone();
    assert!(requests[0].glossary.is_empty());
    assert_eq!(
        requests[1].glossary,
        vec![GlossaryTerm::new("log", Rendering::Translate("registro".to_owned())).unwrap()]
    );
}

const PASSWORD: &str = "open sesame";

fn long_book() -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    vec![
        vec![paragraph(FIRST)],
        vec![paragraph(SECOND)],
        vec![paragraph(THIRD)],
        vec![paragraph(FIRST)],
    ]
}

fn password() -> DocumentPassword {
    DocumentPassword::new(PASSWORD.to_owned())
}

#[tokio::test]
async fn encrypted_document_without_password_asks_for_one() {
    let harness = Harness::locked(long_book(), PASSWORD);
    let result = harness.iris.open_document(Harness::path(), None).await;
    assert!(matches!(
        result,
        Err(AppError::Source(SourceError::Encrypted))
    ));
    assert!(harness.iris.library().unwrap().is_empty());
}

#[tokio::test]
async fn wrong_password_is_reported() {
    let harness = Harness::locked(long_book(), PASSWORD);
    let wrong = DocumentPassword::new("nope".to_owned());
    let result = harness
        .iris
        .open_document(Harness::path(), Some(wrong))
        .await;
    assert!(matches!(
        result,
        Err(AppError::Source(SourceError::WrongPassword))
    ));
}

#[tokio::test]
async fn password_is_remembered_for_later_pages_of_the_session() {
    let harness = Harness::locked(long_book(), PASSWORD);
    let document = harness
        .iris
        .open_document(Harness::path(), Some(password()))
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 3).await.unwrap();
    assert_eq!(view.blocks[0].block.text, FIRST);
}

#[tokio::test]
async fn after_restart_uncached_pages_need_the_document_unlocked() {
    let harness = Harness::locked(long_book(), PASSWORD);
    let document = harness
        .iris
        .open_document(Harness::path(), Some(password()))
        .await
        .unwrap();
    let harness = harness.restart();
    let locked = harness.iris.open_section(document.id, 3).await;
    assert!(matches!(
        locked,
        Err(AppError::Source(SourceError::Encrypted))
    ));
    let wrong = DocumentPassword::new("nope".to_owned());
    assert!(matches!(
        harness.iris.unlock_document(document.id, wrong).await,
        Err(AppError::Source(SourceError::WrongPassword))
    ));
    harness
        .iris
        .unlock_document(document.id, password())
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 3).await.unwrap();
    assert_eq!(view.blocks[0].block.text, FIRST);
}

fn provenance_of(event: &DomainEvent) -> Option<Provenance> {
    match event {
        DomainEvent::BlockTranslated { provenance, .. } => provenance.clone(),
        _ => None,
    }
}

#[tokio::test]
async fn translations_report_engine_prompt_and_time_also_from_cache() {
    let mut harness = Harness::new(vec![vec![paragraph(FIRST)]], 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    let fresh = provenance_of(&harness.next_event(is_translated).await).unwrap();
    assert_eq!(fresh.engine, EngineId::new("external:lmstudio:hy").unwrap());
    assert_eq!(fresh.prompt_version, PromptVersion(1));
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    assert_eq!(view.blocks[0].provenance, Some(fresh));
}

#[tokio::test]
async fn edited_blocks_have_no_provenance() {
    let harness = Harness::new(vec![vec![paragraph(FIRST)]], 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    let block = view.blocks[0].block.id;
    let edited = harness
        .iris
        .edit_block(document.id, 0, block, "Mi versión del párrafo.".to_owned())
        .await
        .unwrap();
    assert_eq!(edited.provenance, None);
}

#[tokio::test]
async fn edited_blocks_report_when_they_were_edited() {
    let harness = Harness::new(vec![vec![paragraph(FIRST), paragraph(SECOND)]], 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    let block = view.blocks[0].block.id;
    let edited = harness
        .iris
        .edit_block(document.id, 0, block, "Mi versión del párrafo.".to_owned())
        .await
        .unwrap();
    let reopened = harness.iris.open_section(document.id, 0).await.unwrap();
    assert_eq!(edited.edited_at, Some(Timestamp(support::NOW)));
    assert_eq!(reopened.blocks[0].edited_at, Some(Timestamp(support::NOW)));
    assert_eq!(reopened.blocks[1].edited_at, None);
}

#[tokio::test]
async fn new_documents_use_the_target_language_set_at_runtime() {
    let harness = Harness::new(book(), 0);
    harness.iris.set_default_target(lang("fr"));
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    assert_eq!(document.target_lang, lang("fr"));
}

#[tokio::test]
async fn pages_render_with_the_width_clamped_to_the_allowed_range() {
    let harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let page = harness
        .iris
        .render_section(document.id, 1, 10)
        .await
        .unwrap();
    assert_eq!(page.png, b"page 1".to_vec());
    assert_eq!(page.width_px, iris_domain::library::MIN_RENDER_WIDTH_PX);
    assert!(matches!(
        harness.iris.render_section(document.id, 9, 800).await,
        Err(AppError::SectionOutOfRange)
    ));
}

#[tokio::test]
async fn encrypted_pages_render_with_the_remembered_password() {
    let harness = Harness::locked(long_book(), PASSWORD);
    let document = harness
        .iris
        .open_document(Harness::path(), Some(password()))
        .await
        .unwrap();
    let page = harness
        .iris
        .render_section(document.id, 3, 800)
        .await
        .unwrap();
    assert_eq!(page.png, b"page 3".to_vec());
}

const COMPACTION: &str = "Compaction throws away duplicate keys in the log and keeps only the most recent update for each key.";
const MERGING: &str = "Segments are merged in the background while reads keep using the old segments until merging finishes.";

fn chaptered_book() -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    vec![
        vec![
            heading("Storage and Retrieval"),
            paragraph(FIRST),
            code("db_get 42"),
        ],
        vec![paragraph(SECOND)],
        vec![
            heading("Replication"),
            heading("Leaders and Followers"),
            paragraph(THIRD),
        ],
        vec![heading("Partitioning"), paragraph(COMPACTION)],
        vec![paragraph(MERGING)],
    ]
}

fn heading_texts(section: &SectionOverview) -> Vec<String> {
    section
        .headings
        .iter()
        .map(|heading| heading.text.clone())
        .collect()
}

#[tokio::test]
async fn overview_lists_headings_of_extracted_sections_and_unknown_progress_for_the_rest() {
    let harness = Harness::new(chaptered_book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let overview = harness.iris.document_overview(document.id).await.unwrap();
    let sections: Vec<u32> = overview.sections.iter().map(|s| s.section).collect();
    assert_eq!(sections, vec![0, 1, 2, 3, 4]);
    assert_eq!(
        heading_texts(&overview.sections[0]),
        vec!["Storage and Retrieval"]
    );
    assert!(overview.sections[1].headings.is_empty());
    assert_eq!(
        heading_texts(&overview.sections[2]),
        vec!["Replication", "Leaders and Followers"]
    );
    let progress: Vec<SectionProgress> = overview.sections.iter().map(|s| s.progress).collect();
    assert_eq!(
        progress,
        vec![
            SectionProgress::Known {
                translated: 0,
                translatable: 2
            },
            SectionProgress::Known {
                translated: 0,
                translatable: 1
            },
            SectionProgress::Known {
                translated: 0,
                translatable: 3
            },
            SectionProgress::Unknown,
            SectionProgress::Unknown,
        ]
    );
    assert!(overview.sections[3].headings.is_empty());
    assert!(overview.sections[4].headings.is_empty());
}

#[tokio::test]
async fn overview_counts_translated_blocks_and_carries_heading_translations() {
    let mut harness = Harness::new(
        vec![
            vec![
                heading("Storage and Retrieval"),
                paragraph(FIRST),
                code("db_get 42"),
            ],
            vec![paragraph(SECOND)],
        ],
        0,
    );
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let overview = harness.iris.document_overview(document.id).await.unwrap();
    assert_eq!(
        overview.sections[0].progress,
        SectionProgress::Known {
            translated: 2,
            translatable: 2
        }
    );
    assert_eq!(
        overview.sections[0].headings[0].translation,
        Some(spanish_of("Storage and Retrieval"))
    );
    assert_eq!(
        overview.sections[1].progress,
        SectionProgress::Known {
            translated: 0,
            translatable: 1
        }
    );
}

#[tokio::test]
async fn overview_counts_user_edits_as_translated() {
    let harness = Harness::new(vec![vec![paragraph(FIRST), paragraph(SECOND)]], 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    harness
        .iris
        .edit_block(
            document.id,
            0,
            view.blocks[1].block.id,
            "Mi versión del párrafo.".to_owned(),
        )
        .await
        .unwrap();
    let overview = harness.iris.document_overview(document.id).await.unwrap();
    assert_eq!(
        overview.sections[0].progress,
        SectionProgress::Known {
            translated: 1,
            translatable: 2
        }
    );
    assert_eq!(overview.sections[0].headings, vec![]);
}

#[tokio::test]
async fn a_new_extractor_keeps_translations_edits_and_notes() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    with_engine(&harness, engine.clone()).await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let edited = view.blocks[2].block.id;
    harness
        .iris
        .edit_block(document.id, 0, edited, KEPT_EDIT.to_owned())
        .await
        .unwrap();
    let note = harness
        .iris
        .add_note(
            document.id,
            NoteDraft {
                section: 0,
                block_id: view.blocks[0].block.id,
                target: DraftTarget::Paragraph,
                text: KEPT_NOTE.to_owned(),
            },
        )
        .await
        .unwrap();
    let extractions = harness.source.extractions.load(Ordering::SeqCst);

    harness.source.upgrade_extractor();
    let reopened = harness.iris.open_section(document.id, 0).await.unwrap();

    assert!(harness.source.extractions.load(Ordering::SeqCst) > extractions);
    assert_eq!(
        reopened.blocks[0].display,
        Display::Translated {
            text: spanish_of(FIRST),
            engine: EngineId::new("external:lmstudio:hy").unwrap()
        }
    );
    assert_eq!(
        reopened.blocks[2].display,
        Display::UserEdit {
            text: KEPT_EDIT.to_owned()
        }
    );
    assert!(harness.drain().await.iter().all(|e| !is_translated(e)));
    assert_eq!(
        engine.request_texts(),
        vec![FIRST.to_owned(), SECOND.to_owned()]
    );
    let notes = harness.iris.document_notes(document.id).await.unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].note.text, note.note.text);
    assert_eq!(notes[0].block_id, Some(reopened.blocks[0].block.id));
}

const KEPT_EDIT: &str = "Cada escritura se añade al final de un registro.";
const KEPT_NOTE: &str = "Check the recovery chapter.";
