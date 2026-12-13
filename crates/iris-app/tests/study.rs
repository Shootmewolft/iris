#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use iris_app::study::{
    GlossaryChange, GlossaryEntry, Retranslation, StudyError, TermDraft, TermRef, TermScope,
};
use iris_app::{AppError, BlockState};
use iris_domain::engine::{EngineId, EngineKind};
use iris_domain::events::{DomainEvent, FailureReason};
use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::library::{BlockId, DocumentId};
use iris_domain::ports::{EngineError, GlossaryRepo, GlossaryScope, TranslateRequest};
use iris_domain::translation::Display;
use support::{Harness, ScriptedEngine, en_es, paragraph, spanish, spanish_of};

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const THIRD: &str = "A storage engine with a log must compact it from time to time so the file does not grow forever.";
const ENGINE: &str = "external:lmstudio:hy";
const FORMAL: &str = "Versión formal: un motor de almacenamiento conserva los datos en el disco y responde a las consultas con rapidez.";

fn book() -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    vec![
        vec![paragraph(FIRST), paragraph(SECOND)],
        vec![paragraph(THIRD)],
    ]
}

fn engine() -> Arc<ScriptedEngine> {
    Arc::new(ScriptedEngine::new(
        ENGINE,
        EngineKind::External,
        None,
        spanish,
    ))
}

fn instructed(request: &TranslateRequest) -> Result<String, EngineError> {
    match request.instruction.as_deref() {
        Some(_) => Ok(FORMAL.to_owned()),
        None => spanish(request),
    }
}

fn term(source: &str, target: &str) -> GlossaryTerm {
    GlossaryTerm::new(source, Rendering::Translate(target.to_owned())).unwrap()
}

fn draft(scope: TermScope, source: &str, target: &str) -> TermDraft {
    TermDraft {
        scope,
        source: source.to_owned(),
        rendering: Rendering::Translate(target.to_owned()),
        replacing: None,
    }
}

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

async fn reading(harness: &mut Harness, engine: Arc<ScriptedEngine>) -> (DocumentId, Vec<BlockId>) {
    harness
        .iris
        .set_engines(vec![engine], EngineId::new(ENGINE).unwrap())
        .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    harness.next_event(is_translated).await;
    harness.next_event(is_translated).await;
    let ids = view.blocks.iter().map(|view| view.block.id).collect();
    (document.id, ids)
}

#[tokio::test]
async fn glossary_lists_both_scopes_with_paragraph_counts_and_overridden_global_terms() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;
    harness.iris.open_section(document, 1).await.unwrap();
    let store = harness.store.clone();
    store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &term("storage engine", "motor"),
        )
        .unwrap();
    store
        .save_term(GlossaryScope::Global, &en_es(), &term("index", "índice"))
        .unwrap();
    store
        .save_term(
            GlossaryScope::Document(document),
            &en_es(),
            &term("Storage engine", "motor de almacenamiento"),
        )
        .unwrap();
    store
        .save_term(
            GlossaryScope::Document(DocumentId(99)),
            &en_es(),
            &term("log", "bitácora"),
        )
        .unwrap();

    let glossary = harness.iris.glossary(document).await.unwrap();

    assert_eq!(glossary.pair, en_es());
    assert_eq!(
        glossary.entries,
        vec![
            GlossaryEntry {
                term: term("index", "índice"),
                scope: TermScope::Global,
                paragraphs: 0,
                overridden: false,
            },
            GlossaryEntry {
                term: term("storage engine", "motor"),
                scope: TermScope::Global,
                paragraphs: 2,
                overridden: true,
            },
            GlossaryEntry {
                term: term("Storage engine", "motor de almacenamiento"),
                scope: TermScope::Document,
                paragraphs: 2,
                overridden: false,
            },
        ]
    );
}

#[tokio::test]
async fn page_glossary_lists_effective_terms_found_on_the_page() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;
    let store = harness.store.clone();
    store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &term("storage engine", "motor"),
        )
        .unwrap();
    store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &term("compact", "compactar"),
        )
        .unwrap();
    store
        .save_term(
            GlossaryScope::Document(document),
            &en_es(),
            &GlossaryTerm::new("log", Rendering::KeepOriginal).unwrap(),
        )
        .unwrap();

    let entries = harness.iris.page_glossary(document, 0).await.unwrap();

    assert_eq!(
        entries,
        vec![
            GlossaryEntry {
                term: GlossaryTerm::new("log", Rendering::KeepOriginal).unwrap(),
                scope: TermScope::Document,
                paragraphs: 1,
                overridden: false,
            },
            GlossaryEntry {
                term: term("storage engine", "motor"),
                scope: TermScope::Global,
                paragraphs: 1,
                overridden: false,
            },
        ]
    );
}

#[tokio::test]
async fn saving_a_term_marks_visible_translations_stale_and_requeues_them() {
    let mut harness = Harness::new(book(), 0);
    let engine = engine();
    let (document, ids) = reading(&mut harness, engine.clone()).await;

    let change = harness
        .iris
        .save_glossary_term(
            document,
            draft(TermScope::Document, "storage engine", "motor"),
        )
        .await
        .unwrap();

    assert_eq!(change, GlossaryChange { requeued: 1 });
    let queued = harness
        .next_event(|event| matches!(event, DomainEvent::BlockQueued { .. }))
        .await;
    assert_eq!(
        queued,
        DomainEvent::BlockQueued {
            document_id: document,
            block_id: ids[0],
        }
    );
    harness.next_event(is_translated).await;
    let last = engine.requests.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last.text, FIRST);
    assert_eq!(last.glossary, vec![term("storage engine", "motor")]);
    assert_eq!(
        harness
            .store
            .terms(GlossaryScope::Document(document), &en_es())
            .unwrap(),
        vec![term("storage engine", "motor")]
    );
    let view = harness.iris.open_section(document, 0).await.unwrap();
    assert!(matches!(view.blocks[0].display, Display::Translated { .. }));
    assert_eq!(view.blocks[0].state, BlockState::Done);
}

#[tokio::test]
async fn stale_blocks_keep_showing_the_previous_translation_until_requeued_work_finishes() {
    let mut harness = Harness::new(book(), 0);
    let gate = Arc::new(tokio::sync::Semaphore::new(2));
    let engine = Arc::new(
        ScriptedEngine::new(ENGINE, EngineKind::External, None, spanish).gated(gate.clone()),
    );
    let (document, _) = reading(&mut harness, engine).await;

    harness
        .iris
        .save_glossary_term(
            document,
            draft(TermScope::Global, "storage engine", "motor"),
        )
        .await
        .unwrap();

    let view = harness.iris.open_section(document, 0).await.unwrap();
    assert_eq!(
        view.blocks[0].display,
        Display::Stale {
            text: spanish_of(FIRST),
            engine: EngineId::new(ENGINE).unwrap(),
        }
    );
    gate.add_permits(1);
}

#[tokio::test]
async fn only_terms_found_on_the_visible_page_requeue_blocks() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;

    let present = harness
        .iris
        .save_glossary_term(document, draft(TermScope::Document, "machine", "máquina"))
        .await
        .unwrap();
    harness.next_event(is_translated).await;
    let absent = harness
        .iris
        .save_glossary_term(document, draft(TermScope::Document, "keyboard", "teclado"))
        .await
        .unwrap();

    assert_eq!(present, GlossaryChange { requeued: 1 });
    assert_eq!(absent, GlossaryChange { requeued: 0 });
}

#[tokio::test]
async fn a_term_of_a_document_not_on_screen_requeues_nothing() {
    let mut harness = Harness::new(book(), 0);
    let (_, _) = reading(&mut harness, engine()).await;
    let other = harness
        .iris
        .open_document(std::path::PathBuf::from("/books/other.pdf"), None)
        .await
        .unwrap();

    let change = harness
        .iris
        .save_glossary_term(
            other.id,
            draft(TermScope::Document, "storage engine", "motor"),
        )
        .await
        .unwrap();

    assert_eq!(change, GlossaryChange { requeued: 0 });
    assert_eq!(
        harness
            .store
            .terms(GlossaryScope::Document(other.id), &en_es())
            .unwrap(),
        vec![term("storage engine", "motor")]
    );
}

#[tokio::test]
async fn blank_terms_are_rejected() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;

    let blank_source = harness
        .iris
        .save_glossary_term(document, draft(TermScope::Global, "   ", "motor"))
        .await;
    let blank_target = harness
        .iris
        .save_glossary_term(document, draft(TermScope::Global, "storage engine", "  "))
        .await;

    assert_eq!(blank_source, Err(StudyError::BlankTerm));
    assert_eq!(blank_target, Err(StudyError::BlankTerm));
    assert!(
        harness
            .store
            .terms(GlossaryScope::Global, &en_es())
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn keep_original_terms_are_saved_without_translation() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;

    harness
        .iris
        .save_glossary_term(
            document,
            TermDraft {
                scope: TermScope::Global,
                source: "log".to_owned(),
                rendering: Rendering::KeepOriginal,
                replacing: None,
            },
        )
        .await
        .unwrap();

    assert_eq!(
        harness
            .store
            .terms(GlossaryScope::Global, &en_es())
            .unwrap(),
        vec![GlossaryTerm::new("log", Rendering::KeepOriginal).unwrap()]
    );
}

#[tokio::test]
async fn updating_a_term_replaces_the_previous_one_even_across_scopes() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;
    harness
        .iris
        .save_glossary_term(
            document,
            draft(TermScope::Document, "storage engine", "motor"),
        )
        .await
        .unwrap();

    harness
        .iris
        .save_glossary_term(
            document,
            TermDraft {
                replacing: Some(TermRef {
                    scope: TermScope::Document,
                    source: "storage engine".to_owned(),
                }),
                ..draft(TermScope::Global, "storage engines", "motores")
            },
        )
        .await
        .unwrap();

    assert!(
        harness
            .store
            .terms(GlossaryScope::Document(document), &en_es())
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        harness
            .store
            .terms(GlossaryScope::Global, &en_es())
            .unwrap(),
        vec![term("storage engines", "motores")]
    );
}

#[tokio::test]
async fn deleting_a_term_requeues_the_blocks_that_used_it() {
    let mut harness = Harness::new(book(), 0);
    harness
        .store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &term("storage engine", "motor"),
        )
        .unwrap();
    let engine = engine();
    let (document, ids) = reading(&mut harness, engine.clone()).await;
    assert_eq!(
        engine.requests.lock().unwrap()[0].glossary,
        vec![term("storage engine", "motor")]
    );

    let change = harness
        .iris
        .delete_glossary_term(
            document,
            TermRef {
                scope: TermScope::Global,
                source: "storage engine".to_owned(),
            },
        )
        .await
        .unwrap();

    assert_eq!(change, GlossaryChange { requeued: 1 });
    assert!(
        harness
            .store
            .terms(GlossaryScope::Global, &en_es())
            .unwrap()
            .is_empty()
    );
    let translated = harness.next_event(is_translated).await;
    assert!(matches!(
        translated,
        DomainEvent::BlockTranslated { block_id, .. } if block_id == ids[0]
    ));
    assert!(
        engine
            .requests
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .glossary
            .is_empty()
    );
}

#[tokio::test]
async fn deleting_a_term_shows_the_earlier_cached_translation_without_requeueing() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;
    harness
        .iris
        .save_glossary_term(
            document,
            draft(TermScope::Global, "storage engine", "motor"),
        )
        .await
        .unwrap();
    harness.next_event(is_translated).await;

    let change = harness
        .iris
        .delete_glossary_term(
            document,
            TermRef {
                scope: TermScope::Global,
                source: "storage engine".to_owned(),
            },
        )
        .await
        .unwrap();

    assert_eq!(change, GlossaryChange { requeued: 0 });
}

#[tokio::test]
async fn instructed_retranslation_returns_a_proposal_without_touching_the_cache() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        ENGINE,
        EngineKind::External,
        None,
        instructed,
    ));
    let (document, ids) = reading(&mut harness, engine.clone()).await;
    let cached = harness.store.translation_count();

    let proposal = harness
        .iris
        .retranslate_with_instruction(document, 0, ids[1], "  more formal ".to_owned())
        .await
        .unwrap();

    assert_eq!(
        proposal,
        Retranslation {
            text: FORMAL.to_owned(),
            engine: EngineId::new(ENGINE).unwrap(),
        }
    );
    let sent = engine.requests.lock().unwrap().last().cloned().unwrap();
    assert_eq!(sent.text, SECOND);
    assert_eq!(sent.instruction.as_deref(), Some("more formal"));
    assert_eq!(sent.context, Some(spanish_of(FIRST)));
    assert_eq!(harness.store.translation_count(), cached);
    let view = harness.iris.open_section(document, 0).await.unwrap();
    assert_eq!(
        view.blocks[1].display,
        Display::Translated {
            text: spanish_of(SECOND),
            engine: EngineId::new(ENGINE).unwrap(),
        }
    );
}

#[tokio::test]
async fn saving_an_instructed_proposal_marks_the_paragraph_as_edited() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        ENGINE,
        EngineKind::External,
        None,
        instructed,
    ));
    let (document, ids) = reading(&mut harness, engine).await;
    let proposal = harness
        .iris
        .retranslate_with_instruction(document, 0, ids[0], "more formal".to_owned())
        .await
        .unwrap();

    let saved = harness
        .iris
        .edit_block(document, 0, ids[0], proposal.text)
        .await
        .unwrap();

    assert_eq!(
        saved.display,
        Display::UserEdit {
            text: FORMAL.to_owned()
        }
    );
}

#[tokio::test]
async fn blank_instruction_asks_for_a_plain_version() {
    let mut harness = Harness::new(book(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        ENGINE,
        EngineKind::External,
        None,
        instructed,
    ));
    let (document, ids) = reading(&mut harness, engine.clone()).await;

    let proposal = harness
        .iris
        .retranslate_with_instruction(document, 0, ids[0], "   ".to_owned())
        .await
        .unwrap();

    assert_eq!(proposal.text, spanish_of(FIRST));
    let sent = engine.requests.lock().unwrap().last().cloned().unwrap();
    assert_eq!(sent.instruction, None);
}

#[tokio::test]
async fn instructed_retranslation_without_an_engine_fails() {
    let harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();

    let result = harness
        .iris
        .retranslate_with_instruction(document.id, 0, view.blocks[0].block.id, "formal".to_owned())
        .await;

    assert_eq!(
        result,
        Err(StudyError::Retranslation(FailureReason::EngineUnavailable))
    );
}

#[tokio::test]
async fn instructed_retranslation_of_an_unknown_block_fails() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness, engine()).await;

    let result = harness
        .iris
        .retranslate_with_instruction(document, 0, BlockId(404), "formal".to_owned())
        .await;

    assert_eq!(result, Err(StudyError::App(AppError::BlockNotFound)));
}

#[tokio::test]
async fn reverting_an_edit_restores_the_machine_translation() {
    let mut harness = Harness::new(book(), 0);
    let (document, ids) = reading(&mut harness, engine()).await;
    harness
        .iris
        .edit_block(document, 0, ids[0], "Mi versión.".to_owned())
        .await
        .unwrap();

    let reverted = harness.iris.revert_edit(document, 0, ids[0]).await.unwrap();

    assert_eq!(
        reverted.display,
        Display::Translated {
            text: spanish_of(FIRST),
            engine: EngineId::new(ENGINE).unwrap(),
        }
    );
    assert_eq!(reverted.state, BlockState::Done);
    let view = harness.iris.open_section(document, 0).await.unwrap();
    assert_eq!(view.blocks[0].display, reverted.display);
}

#[tokio::test]
async fn reverting_an_edit_without_machine_translation_queues_the_block() {
    let mut harness = Harness::new(book(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    let block_id = view.blocks[0].block.id;
    harness
        .iris
        .edit_block(document.id, 0, block_id, "Mi versión.".to_owned())
        .await
        .unwrap();
    harness.drain().await;

    let reverted = harness
        .iris
        .revert_edit(document.id, 0, block_id)
        .await
        .unwrap();

    assert_eq!(reverted.display, Display::Source);
    assert_eq!(reverted.state, BlockState::Queued);
    let queued = harness
        .next_event(|event| matches!(event, DomainEvent::BlockQueued { .. }))
        .await;
    assert_eq!(
        queued,
        DomainEvent::BlockQueued {
            document_id: document.id,
            block_id,
        }
    );
}
