#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use iris_app::study::{GlossaryChange, GlossaryEntry, StudyError, TermDraft, TermRef, TermScope};
use iris_domain::engine::{EngineId, EngineKind};
use iris_domain::events::DomainEvent;
use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::language::LanguagePair;
use iris_domain::library::{BlockId, DocumentId};
use iris_domain::ports::{GlossaryRepo, GlossaryScope};
use support::{Harness, ScriptedEngine, en_es, lang, paragraph, spanish};

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const THIRD: &str = "A storage engine with a log must compact it from time to time so the file does not grow forever.";
const ENGINE: &str = "external:lmstudio:hy";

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

fn en_fr() -> LanguagePair {
    LanguagePair::new(lang("en"), lang("fr"))
}

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

async fn reading(harness: &mut Harness) -> (DocumentId, Vec<BlockId>) {
    harness
        .iris
        .set_engines(vec![engine()], EngineId::new(ENGINE).unwrap())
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
async fn global_glossary_lists_only_global_terms_of_the_default_pair_with_library_counts() {
    let mut harness = Harness::new(book(), 0);
    let (document, _) = reading(&mut harness).await;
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
        .save_term(GlossaryScope::Global, &en_fr(), &term("log", "journal"))
        .unwrap();
    store
        .save_term(
            GlossaryScope::Document(document),
            &en_es(),
            &term("write", "escritura"),
        )
        .unwrap();

    let glossary = harness.iris.global_glossary().await.unwrap();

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
                overridden: false,
            },
        ]
    );
}

#[tokio::test]
async fn global_glossary_without_documents_is_empty_for_the_default_pair() {
    let harness = Harness::new(book(), 0);

    let glossary = harness.iris.global_glossary().await.unwrap();

    assert_eq!(glossary.pair, en_es());
    assert!(glossary.entries.is_empty());
}

#[tokio::test]
async fn saving_a_global_term_without_a_document_stores_it_and_requeues_visible_blocks() {
    let mut harness = Harness::new(book(), 0);
    let (document, ids) = reading(&mut harness).await;

    let change = harness
        .iris
        .save_global_glossary_term(draft(TermScope::Document, "storage engine", "motor"))
        .await
        .unwrap();

    assert_eq!(change, GlossaryChange { requeued: 1 });
    assert_eq!(
        harness
            .store
            .terms(GlossaryScope::Global, &en_es())
            .unwrap(),
        vec![term("storage engine", "motor")]
    );
    assert!(
        harness
            .store
            .terms(GlossaryScope::Document(document), &en_es())
            .unwrap()
            .is_empty()
    );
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
}

#[tokio::test]
async fn saving_a_global_term_replaces_the_previous_global_term() {
    let harness = Harness::new(book(), 0);
    harness
        .store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &term("storage engine", "motor"),
        )
        .unwrap();

    let change = harness
        .iris
        .save_global_glossary_term(TermDraft {
            replacing: Some(TermRef {
                scope: TermScope::Global,
                source: "storage engine".to_owned(),
            }),
            ..draft(TermScope::Global, "storage engines", "motores")
        })
        .await
        .unwrap();

    assert_eq!(change, GlossaryChange { requeued: 0 });
    assert_eq!(
        harness
            .store
            .terms(GlossaryScope::Global, &en_es())
            .unwrap(),
        vec![term("storage engines", "motores")]
    );
}

#[tokio::test]
async fn blank_global_terms_are_rejected() {
    let harness = Harness::new(book(), 0);

    let blank_source = harness
        .iris
        .save_global_glossary_term(draft(TermScope::Global, "   ", "motor"))
        .await;
    let blank_target = harness
        .iris
        .save_global_glossary_term(draft(TermScope::Global, "storage engine", "  "))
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
async fn deleting_a_global_term_without_a_document_removes_it_and_requeues_visible_blocks() {
    let mut harness = Harness::new(book(), 0);
    harness
        .store
        .save_term(
            GlossaryScope::Global,
            &en_es(),
            &term("storage engine", "motor"),
        )
        .unwrap();
    let (_, ids) = reading(&mut harness).await;

    let change = harness
        .iris
        .delete_global_glossary_term("storage engine".to_owned())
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
}
