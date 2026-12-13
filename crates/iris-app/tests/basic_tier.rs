#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use iris_app::AppError;
use iris_domain::engine::{EngineKind, Tier};
use iris_domain::events::DomainEvent;
use iris_domain::library::ExtractedBlock;
use iris_domain::ports::TranslationEngine;
use iris_domain::translation::Display;
use support::{Harness, ScriptedEngine, paragraph, spanish, spanish_of};

const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const MAIN: &str = "sidecar:hy-mt2";
const BASIC: &str = "basic:opus-mt-en-es";

fn book() -> Vec<Vec<ExtractedBlock>> {
    vec![vec![paragraph(FIRST)]]
}

fn echoing_main() -> Arc<ScriptedEngine> {
    Arc::new(ScriptedEngine::new(
        MAIN,
        EngineKind::Sidecar,
        Some(Tier::Medium),
        |request| Ok(request.text.clone()),
    ))
}

fn basic() -> Arc<ScriptedEngine> {
    Arc::new(ScriptedEngine::new(
        BASIC,
        EngineKind::Basic,
        Some(Tier::Basic),
        spanish,
    ))
}

#[tokio::test]
async fn a_failed_paragraph_is_translated_with_the_basic_tier_on_request() {
    let mut harness = Harness::new(book(), 0);
    let main = echoing_main();
    let basic = basic();
    harness
        .iris
        .set_engines(
            vec![main.clone(), basic.clone()],
            main.descriptor().id.clone(),
        )
        .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    let block_id = view.blocks[0].block.id;
    harness
        .next_event(|event| matches!(event, DomainEvent::BlockFailed { .. }))
        .await;
    assert!(basic.request_texts().is_empty());

    assert!(harness.iris.has_basic_engine().await);
    harness
        .iris
        .translate_with_basic(document.id, 0, block_id)
        .await
        .unwrap();

    let translated = harness
        .next_event(|event| matches!(event, DomainEvent::BlockTranslated { .. }))
        .await;
    let DomainEvent::BlockTranslated {
        display: Display::Translated { text, .. },
        ..
    } = translated
    else {
        panic!("expected a translation");
    };
    assert_eq!(text, spanish_of(FIRST));
    assert_eq!(basic.request_texts(), vec![FIRST.to_owned()]);
}

#[tokio::test]
async fn asking_for_the_basic_tier_without_it_installed_is_refused() {
    let harness = Harness::new(book(), 0);
    let main = echoing_main();
    harness
        .iris
        .set_engines(vec![main.clone()], main.descriptor().id.clone())
        .await;
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();

    assert!(!harness.iris.has_basic_engine().await);
    assert_eq!(
        harness
            .iris
            .translate_with_basic(document.id, 0, view.blocks[0].block.id)
            .await,
        Err(AppError::BasicUnavailable)
    );
}
