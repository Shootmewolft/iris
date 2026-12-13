#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::time::Instant;

use iris_domain::engine::{EngineKind, Tier};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::ports::{EngineError, RequestKind, TranslateRequest, TranslationEngine};
use iris_domain::translation::is_plausible;
use iris_engines::opus_mt::{OPUS_MT_EN_ES_ENGINE_ID, OpusMtEngine, split_sentences, supports};

const MODEL_DIR_VAR: &str = "IRIS_OPUS_MT_DIR";
const SAMPLE: &str = "The storage engine keeps data on disk.";

fn pair(source: &str, target: &str) -> LanguagePair {
    LanguagePair::new(
        LanguageCode::parse(source).unwrap(),
        LanguageCode::parse(target).unwrap(),
    )
}

fn request(text: &str, pair: LanguagePair) -> TranslateRequest {
    TranslateRequest {
        text: text.to_owned(),
        pair,
        context: None,
        glossary: Vec::new(),
        kind: RequestKind::Paragraph,
        instruction: None,
    }
}

fn missing_model_dir() -> PathBuf {
    tempfile::tempdir().unwrap().path().join("absent")
}

#[test]
fn splits_on_sentence_terminators() {
    assert_eq!(
        split_sentences("The log grows. Is it safe? Yes! It is."),
        vec!["The log grows.", "Is it safe?", "Yes!", "It is."]
    );
}

#[test]
fn keeps_abbreviations_inside_a_sentence() {
    assert_eq!(
        split_sentences("Use a fast store, e.g. Redis or i.e. Memcached. Then ask Dr. Smith."),
        vec![
            "Use a fast store, e.g. Redis or i.e. Memcached.",
            "Then ask Dr. Smith."
        ]
    );
}

#[test]
fn keeps_decimals_inside_a_sentence() {
    assert_eq!(
        split_sentences("Throughput rose 3.5 times. Latency fell to 0.25 ms."),
        vec!["Throughput rose 3.5 times.", "Latency fell to 0.25 ms."]
    );
}

#[test]
fn keeps_single_letter_initials_inside_a_sentence() {
    assert_eq!(
        split_sentences("J. R. R. Tolkien wrote it. Read it."),
        vec!["J. R. R. Tolkien wrote it.", "Read it."]
    );
}

#[test]
fn does_not_split_before_a_lowercase_word() {
    assert_eq!(
        split_sentences("The value is approx. ten units."),
        vec!["The value is approx. ten units."]
    );
}

#[test]
fn keeps_closing_quotes_with_their_sentence() {
    assert_eq!(
        split_sentences("He said \"stop.\" Then he left."),
        vec!["He said \"stop.\"", "Then he left."]
    );
}

#[test]
fn collapses_whitespace_and_line_breaks() {
    assert_eq!(
        split_sentences("  The log\n grows   fast.\n\nIt   is safe.  "),
        vec!["The log grows fast.", "It is safe."]
    );
}

#[test]
fn keeps_text_without_terminator_as_one_sentence() {
    assert_eq!(split_sentences("A heading"), vec!["A heading"]);
}

#[test]
fn yields_nothing_for_blank_text() {
    assert!(split_sentences(" \n\t ").is_empty());
}

#[test]
fn supports_english_to_spanish_only() {
    assert!(supports(&pair("en", "es")));
    assert!(!supports(&pair("es", "en")));
    assert!(!supports(&pair("en", "fr")));
    assert!(!supports(&pair("de", "es")));
}

#[test]
fn describes_itself_as_the_basic_tier_engine() {
    let engine = OpusMtEngine::new(missing_model_dir()).unwrap();
    let descriptor = engine.descriptor();
    assert_eq!(descriptor.id.as_str(), OPUS_MT_EN_ES_ENGINE_ID);
    assert_eq!(descriptor.kind, EngineKind::Basic);
    assert_eq!(descriptor.tier, Some(Tier::Basic));
}

#[tokio::test]
async fn is_unavailable_without_model_files() {
    let engine = OpusMtEngine::new(missing_model_dir()).unwrap();
    assert!(!engine.is_available().await);
}

#[tokio::test]
async fn rejects_unsupported_pairs_without_loading_the_model() {
    let engine = OpusMtEngine::new(missing_model_dir()).unwrap();
    let result = engine.translate(&request(SAMPLE, pair("en", "fr"))).await;
    assert!(matches!(result, Err(EngineError::Rejected { .. })));
}

#[tokio::test]
async fn reports_unavailable_when_model_files_are_missing() {
    let engine = OpusMtEngine::new(missing_model_dir()).unwrap();
    let result = engine.translate(&request(SAMPLE, pair("en", "es"))).await;
    assert_eq!(result, Err(EngineError::Unavailable));
}

#[tokio::test]
#[ignore = "needs the Opus-MT en-es model directory in IRIS_OPUS_MT_DIR"]
async fn translates_english_to_plausible_spanish() {
    let model_dir = PathBuf::from(std::env::var_os(MODEL_DIR_VAR).expect(MODEL_DIR_VAR));
    let engine = OpusMtEngine::new(model_dir).unwrap();
    assert!(engine.is_available().await);
    let english_to_spanish = pair("en", "es");

    let started = Instant::now();
    let translated = engine
        .translate(&request(SAMPLE, english_to_spanish.clone()))
        .await
        .unwrap();
    let first_call = started.elapsed();

    let started = Instant::now();
    let warm = engine
        .translate(&request(SAMPLE, english_to_spanish.clone()))
        .await
        .unwrap();
    let per_sentence = started.elapsed();

    let paragraph = "Dr. Smith measured 3.5 GB of logs. The cache, e.g. the page cache, helps. Writes are append-only.";
    let started = Instant::now();
    let paragraph_translation = engine
        .translate(&request(paragraph, english_to_spanish.clone()))
        .await
        .unwrap();
    let paragraph_time = started.elapsed();
    let sentences = split_sentences(paragraph).len();

    println!("translation: {translated}");
    println!("first call including model load: {first_call:?}");
    println!("warm time per sentence: {per_sentence:?}");
    println!("paragraph: {paragraph_translation}");
    println!(
        "paragraph of {sentences} sentences: {paragraph_time:?} ({:?} per sentence)",
        paragraph_time / u32::try_from(sentences).unwrap()
    );

    assert_eq!(translated, warm);
    assert!(is_plausible(SAMPLE, &translated, &english_to_spanish));
    assert!(is_plausible(
        paragraph,
        &paragraph_translation,
        &english_to_spanish
    ));
}
