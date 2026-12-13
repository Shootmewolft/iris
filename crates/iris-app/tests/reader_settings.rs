#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use iris_domain::engine::EngineKind;
use iris_domain::events::DomainEvent;
use iris_domain::ocr::DEFAULT_OCR_FLAG_BELOW;
use iris_domain::ports::TranslationEngine;
use support::{Harness, ScriptedEngine, lang, paragraph, spanish, spanish_of};

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const STRICT_OCR_FLAG_BELOW: f32 = 0.85;
const THIRD: &str = "Reads must scan the whole log unless an index points straight to the most recent value of a key.";

fn three_paragraphs() -> Vec<Vec<iris_domain::library::ExtractedBlock>> {
    vec![vec![paragraph(FIRST), paragraph(SECOND), paragraph(THIRD)]]
}

fn is_translated(event: &DomainEvent) -> bool {
    matches!(event, DomainEvent::BlockTranslated { .. })
}

async fn translate_all(harness: &mut Harness) -> Arc<ScriptedEngine> {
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
    for _ in 0..3 {
        harness.next_event(is_translated).await;
    }
    engine
}

fn context_of(engine: &ScriptedEngine, text: &str) -> Option<String> {
    engine
        .requests
        .lock()
        .unwrap()
        .iter()
        .find(|request| request.text == text)
        .unwrap()
        .context
        .clone()
}

#[tokio::test]
async fn two_context_paragraphs_send_both_previous_translations_in_order() {
    let mut harness = Harness::new(three_paragraphs(), 0);
    harness.iris.set_context_paragraphs(2);
    let engine = translate_all(&mut harness).await;
    assert_eq!(context_of(&engine, FIRST), None);
    assert_eq!(context_of(&engine, SECOND), Some(spanish_of(FIRST)));
    assert_eq!(
        context_of(&engine, THIRD),
        Some(format!("{}\n\n{}", spanish_of(FIRST), spanish_of(SECOND)))
    );
}

#[tokio::test]
async fn zero_context_paragraphs_send_no_context() {
    let mut harness = Harness::new(three_paragraphs(), 0);
    harness.iris.set_context_paragraphs(0);
    let engine = translate_all(&mut harness).await;
    for text in [FIRST, SECOND, THIRD] {
        assert_eq!(context_of(&engine, text), None);
    }
}

#[tokio::test]
async fn the_default_sends_only_the_previous_paragraph() {
    let mut harness = Harness::new(three_paragraphs(), 0);
    let engine = translate_all(&mut harness).await;
    assert_eq!(context_of(&engine, THIRD), Some(spanish_of(SECOND)));
}

#[tokio::test]
async fn a_fixed_document_language_replaces_detection() {
    let harness = Harness::new(three_paragraphs(), 0);
    harness.iris.set_fixed_source(Some(lang("fr")));
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    assert_eq!(document.source_lang, Some(lang("fr")));
}

#[tokio::test]
async fn automatic_document_language_still_detects() {
    let harness = Harness::new(three_paragraphs(), 0);
    harness.iris.set_fixed_source(None);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    assert_eq!(document.source_lang, Some(lang("en")));
}

#[tokio::test]
async fn section_view_carries_the_default_ocr_flag_threshold() {
    let harness = Harness::new(three_paragraphs(), 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();

    let view = harness.iris.open_section(document.id, 0).await.unwrap();

    assert_eq!(view.ocr_flag_below, DEFAULT_OCR_FLAG_BELOW);
}

#[tokio::test]
async fn section_view_carries_the_configured_ocr_flag_threshold() {
    let harness = Harness::new(three_paragraphs(), 0);
    harness.iris.set_ocr_flag_below(STRICT_OCR_FLAG_BELOW);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();

    let view = harness.iris.open_section(document.id, 0).await.unwrap();

    assert_eq!(view.ocr_flag_below, STRICT_OCR_FLAG_BELOW);
}

#[tokio::test]
async fn section_view_blocks_carry_their_stored_ocr_confidence() {
    let recognized = iris_domain::library::ExtractedBlock {
        ocr_confidence: Some(0.42),
        ..paragraph(FIRST)
    };
    let harness = Harness::new(vec![vec![recognized, paragraph(SECOND)]], 0);
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();

    let view = harness.iris.open_section(document.id, 0).await.unwrap();

    assert_eq!(view.blocks[0].block.ocr_confidence, Some(0.42));
    assert_eq!(view.blocks[1].block.ocr_confidence, None);
}
