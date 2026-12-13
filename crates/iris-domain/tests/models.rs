#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use iris_domain::engine::Tier;
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::models::{
    Cancellation, CatalogEntry, LanguageCoverage, ModelFormat, ModelId, ModelLicense, ModelRole,
    StartupEngine, basic_fallback, choose_startup_engine,
};

const BASIC_ID: &str = "opus-mt-en-es";
const MEDIUM_ID: &str = "hy-mt2-1.8b-q4-k-m";
const HIGH_ID: &str = "hy-mt2-7b-q4-k-m";

fn pair(source: &str, target: &str) -> LanguagePair {
    LanguagePair::new(
        LanguageCode::parse(source).unwrap(),
        LanguageCode::parse(target).unwrap(),
    )
}

fn basic() -> CatalogEntry {
    CatalogEntry {
        id: ModelId::new(BASIC_ID).unwrap(),
        display_name: "Opus-MT en-es".to_owned(),
        tier: Tier::Basic,
        role: ModelRole::Primary,
        format: ModelFormat::OpusMt,
        license: ModelLicense::Apache2,
        languages: LanguageCoverage::Pairs(vec![pair("en", "es")]),
        size_bytes: 300,
    }
}

fn gguf(id: &str, tier: Tier) -> CatalogEntry {
    CatalogEntry {
        id: ModelId::new(id).unwrap(),
        display_name: id.to_owned(),
        tier,
        role: ModelRole::Primary,
        format: ModelFormat::Gguf,
        license: ModelLicense::Apache2,
        languages: LanguageCoverage::Multilingual,
        size_bytes: 1_000,
    }
}

fn id(raw: &str) -> ModelId {
    ModelId::new(raw).unwrap()
}

#[test]
fn model_id_rejects_blank_input() {
    assert!(ModelId::new("  ").is_err());
    assert_eq!(ModelId::new(" opus ").unwrap().as_str(), "opus");
}

#[test]
fn pair_coverage_supports_only_listed_pairs() {
    let entry = basic();
    assert!(entry.supports(&pair("en", "es")));
    assert!(!entry.supports(&pair("fr", "es")));
    assert!(gguf(MEDIUM_ID, Tier::Medium).supports(&pair("fr", "de")));
}

#[test]
fn attribution_is_required_only_for_attribution_licenses() {
    assert!(ModelLicense::CcBy4.requires_attribution());
    assert!(!ModelLicense::Apache2.requires_attribution());
    assert!(!ModelLicense::Mit.requires_attribution());
}

#[test]
fn installed_preferred_model_wins() {
    let installed = [basic(), gguf(MEDIUM_ID, Tier::Medium)];
    let choice = choose_startup_engine(Some(&id(MEDIUM_ID)), &installed, &pair("en", "es"), true);
    assert_eq!(choice, StartupEngine::Catalog(id(MEDIUM_ID)));
}

#[test]
fn basic_covers_while_the_preferred_model_is_missing() {
    let installed = [basic()];
    let choice = choose_startup_engine(Some(&id(HIGH_ID)), &installed, &pair("en", "es"), false);
    assert_eq!(choice, StartupEngine::Catalog(id(BASIC_ID)));
}

#[test]
fn basic_is_skipped_when_it_does_not_support_the_pair() {
    let installed = [basic()];
    let choice = choose_startup_engine(Some(&id(HIGH_ID)), &installed, &pair("fr", "es"), false);
    assert_eq!(choice, StartupEngine::Configured);
}

#[test]
fn preferred_basic_is_skipped_when_it_does_not_support_the_pair() {
    let installed = [basic()];
    let choice = choose_startup_engine(Some(&id(BASIC_ID)), &installed, &pair("de", "es"), true);
    assert_eq!(choice, StartupEngine::Configured);
}

#[test]
fn configured_engine_is_kept_over_basic() {
    let installed = [basic()];
    let choice = choose_startup_engine(Some(&id(HIGH_ID)), &installed, &pair("en", "es"), true);
    assert_eq!(choice, StartupEngine::Configured);
}

#[test]
fn configured_engine_is_kept_when_nothing_is_installed() {
    let choice = choose_startup_engine(Some(&id(HIGH_ID)), &[], &pair("en", "es"), true);
    assert_eq!(choice, StartupEngine::Configured);
}

#[test]
fn installed_basic_backs_up_a_larger_main_engine() {
    let installed = [basic(), gguf(MEDIUM_ID, Tier::Medium)];
    let fallback = basic_fallback(Some(&id(MEDIUM_ID)), &installed, &pair("en", "es"));
    assert_eq!(fallback, Some(id(BASIC_ID)));
}

#[test]
fn installed_basic_backs_up_an_external_engine() {
    let fallback = basic_fallback(None, &[basic()], &pair("en", "es"));
    assert_eq!(fallback, Some(id(BASIC_ID)));
}

#[test]
fn basic_is_no_backup_for_itself() {
    let fallback = basic_fallback(Some(&id(BASIC_ID)), &[basic()], &pair("en", "es"));
    assert_eq!(fallback, None);
}

#[test]
fn basic_is_no_backup_for_a_pair_it_does_not_translate() {
    let fallback = basic_fallback(Some(&id(MEDIUM_ID)), &[basic()], &pair("fr", "es"));
    assert_eq!(fallback, None);
}

#[test]
fn cancellation_runs_listeners_once() {
    let cancellation = Cancellation::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    cancellation.on_cancel(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    assert!(!cancellation.is_cancelled());
    cancellation.cancel();
    cancellation.cancel();
    assert!(cancellation.is_cancelled());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn listener_added_after_cancel_runs_immediately() {
    let cancellation = Cancellation::new();
    cancellation.clone().cancel();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    cancellation.on_cancel(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
