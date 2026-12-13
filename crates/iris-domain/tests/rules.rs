#![allow(clippy::unwrap_used)]

use iris_domain::document::{BlockKind, ContentHasher, TextHash, is_translatable};
use iris_domain::engine::{EngineDescriptor, EngineId, EngineKind, Tier, next_fallback};
use iris_domain::glossary::{Glossary, GlossaryHash, GlossaryTerm, Rendering};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::privacy::{PrivacyError, check_endpoint_host};
use iris_domain::queue::{Job, Priority, is_obsolete, priority_for_section, sort_jobs};
use iris_domain::translation::{
    CacheKey, Display, Expectation, PromptVersion, StoredTranslation, Timestamp, UserEdit,
    select_display,
};

fn en_es() -> LanguagePair {
    LanguagePair::new(
        LanguageCode::parse("en").unwrap(),
        LanguageCode::parse("es").unwrap(),
    )
}

fn en_en() -> LanguagePair {
    LanguagePair::new(
        LanguageCode::parse("en").unwrap(),
        LanguageCode::parse("en").unwrap(),
    )
}

fn term(source: &str, target: &str) -> GlossaryTerm {
    GlossaryTerm::new(source, Rendering::Translate(target.to_owned())).unwrap()
}

#[test]
fn language_code_accepts_lowercase_iso_codes() {
    assert_eq!(LanguageCode::parse("es").unwrap().as_str(), "es");
    assert_eq!(LanguageCode::parse("EN").unwrap().as_str(), "en");
}

#[test]
fn language_code_rejects_malformed_codes() {
    assert!(LanguageCode::parse("").is_err());
    assert!(LanguageCode::parse("e").is_err());
    assert!(LanguageCode::parse("english").is_err());
    assert!(LanguageCode::parse("e1").is_err());
}

#[test]
fn text_hash_ignores_whitespace_differences() {
    assert_eq!(
        TextHash::of("A  storage\nengine "),
        TextHash::of("A storage engine")
    );
}

#[test]
fn text_hash_differs_for_different_text() {
    assert_ne!(TextHash::of("log"), TextHash::of("logs"));
}

#[test]
fn content_hasher_is_independent_of_chunking() {
    let mut whole = ContentHasher::new();
    whole.update(b"iris reads books");
    let mut chunked = ContentHasher::new();
    chunked.update(b"iris ");
    chunked.update(b"reads books");
    assert_eq!(whole.finish(), chunked.finish());
}

#[test]
fn code_formula_and_reference_blocks_are_not_translatable() {
    assert!(!is_translatable(BlockKind::Code, "fn main() {}"));
    assert!(!is_translatable(BlockKind::Formula, "I = 1"));
    assert!(!is_translatable(
        BlockKind::Reference,
        "[1] A. Author. Title. 2019."
    ));
}

#[test]
fn paragraph_made_only_of_a_url_is_not_translatable() {
    assert!(!is_translatable(
        BlockKind::Paragraph,
        "https://example.org/tiny-kv"
    ));
}

#[test]
fn prose_paragraph_is_translatable() {
    assert!(is_translatable(BlockKind::Paragraph, "Writes are fast."));
    assert!(is_translatable(
        BlockKind::Caption,
        "Figure 3-1. An append-only log."
    ));
}

#[test]
fn glossary_applies_only_terms_present_as_whole_words() {
    let glossary = Glossary::new(
        en_es(),
        vec![term("log", "registro"), term("throughput", "rendimiento")],
    );
    let applied = glossary.applied_to("A Log is not a catalog.");
    assert_eq!(applied.terms().len(), 1);
    assert_eq!(applied.terms()[0].source(), "log");
}

#[test]
fn glossary_matches_multiword_and_hyphenated_terms() {
    let glossary = Glossary::new(
        en_es(),
        vec![
            term("storage engine", "motor de almacenamiento"),
            term("append-only", "de solo anexión"),
        ],
    );
    let applied = glossary.applied_to("An append-only storage engine.");
    assert_eq!(applied.terms().len(), 2);
}

#[test]
fn document_glossary_overrides_global_term() {
    let global = Glossary::new(
        en_es(),
        vec![term("log", "bitácora"), term("closure", "clausura")],
    );
    let document = Glossary::new(en_es(), vec![term("log", "registro")]);
    let effective = Glossary::effective(&global, &document);
    let applied = effective.applied_to("The log and the closure.");
    let log = applied
        .terms()
        .iter()
        .find(|t| t.source() == "log")
        .unwrap();
    assert_eq!(
        log.rendering(),
        &Rendering::Translate("registro".to_owned())
    );
    assert_eq!(applied.terms().len(), 2);
}

#[test]
fn keep_original_rendering_is_supported() {
    let glossary = Glossary::new(
        en_es(),
        vec![GlossaryTerm::new("closure", Rendering::KeepOriginal).unwrap()],
    );
    let applied = glossary.applied_to("A closure owns the file.");
    assert_eq!(applied.terms()[0].rendering(), &Rendering::KeepOriginal);
}

#[test]
fn glossary_term_rejects_blank_source() {
    assert!(GlossaryTerm::new("  ", Rendering::KeepOriginal).is_err());
}

#[test]
fn applied_glossary_hash_ignores_unrelated_terms() {
    let before = Glossary::new(en_es(), vec![term("log", "registro")]);
    let after = Glossary::new(
        en_es(),
        vec![term("log", "registro"), term("throughput", "caudal")],
    );
    let text = "Every write goes to the log.";
    assert_eq!(
        before.applied_to(text).hash(),
        after.applied_to(text).hash()
    );
}

#[test]
fn applied_glossary_hash_changes_when_applied_term_changes() {
    let before = Glossary::new(en_es(), vec![term("log", "registro")]);
    let after = Glossary::new(en_es(), vec![term("log", "bitácora")]);
    let text = "Every write goes to the log.";
    assert_ne!(
        before.applied_to(text).hash(),
        after.applied_to(text).hash()
    );
}

#[test]
fn empty_applied_glossary_has_the_empty_hash() {
    let glossary = Glossary::new(en_es(), vec![term("log", "registro")]);
    assert_eq!(
        glossary.applied_to("Nothing here.").hash(),
        GlossaryHash::empty()
    );
}

fn engine(id: &str, kind: EngineKind, tier: Option<Tier>) -> EngineDescriptor {
    EngineDescriptor::new(EngineId::new(id).unwrap(), kind, tier)
}

fn key(
    text: &str,
    engine_id: &str,
    pair: LanguagePair,
    prompt: u32,
    glossary: GlossaryHash,
) -> CacheKey {
    CacheKey {
        text_hash: TextHash::of(text),
        pair,
        engine_id: EngineId::new(engine_id).unwrap(),
        prompt_version: PromptVersion(prompt),
        glossary_hash: glossary,
    }
}

fn stored(key: CacheKey, text: &str, tier: Option<Tier>, at: i64) -> StoredTranslation {
    StoredTranslation {
        key,
        text: text.to_owned(),
        tier,
        created_at: Timestamp(at),
        duration_ms: STORED_DURATION_MS,
    }
}

const STORED_DURATION_MS: u64 = 4_200;

const CONFIGURED_ENGINES: [&str; 5] = [
    "iris:hy-mt2-1.8b",
    "iris:hy-mt2-7b",
    "iris:opus-mt-en-es",
    "external:lmstudio:a",
    "external:ollama:b",
];

fn expectation(source: &str) -> Expectation {
    Expectation {
        text_hash: TextHash::of(source),
        pair: en_es(),
        prompt_versions: CONFIGURED_ENGINES
            .iter()
            .map(|id| (EngineId::new(id).unwrap(), PromptVersion(1)))
            .collect(),
        glossary_hash: GlossaryHash::empty(),
        active_engine: Some(EngineId::new("iris:hy-mt2-1.8b").unwrap()),
    }
}

const SOURCE: &str = "Writes are fast.";

#[test]
fn user_edit_wins_over_any_translation() {
    let translations = vec![stored(
        key(
            SOURCE,
            "iris:hy-mt2-1.8b",
            en_es(),
            1,
            GlossaryHash::empty(),
        ),
        "Las escrituras son rápidas.",
        Some(Tier::Medium),
        1,
    )];
    let edit = UserEdit {
        text: "Escribir es rápido.".to_owned(),
        edited_at: Timestamp(2),
    };
    let display = select_display(&expectation(SOURCE), Some(&edit), &translations);
    assert_eq!(
        display,
        Display::UserEdit {
            text: "Escribir es rápido.".to_owned()
        }
    );
}

#[test]
fn active_engine_translation_wins_over_higher_tier() {
    let translations = vec![
        stored(
            key(SOURCE, "iris:hy-mt2-7b", en_es(), 1, GlossaryHash::empty()),
            "siete",
            Some(Tier::High),
            1,
        ),
        stored(
            key(
                SOURCE,
                "iris:hy-mt2-1.8b",
                en_es(),
                1,
                GlossaryHash::empty(),
            ),
            "uno",
            Some(Tier::Medium),
            1,
        ),
    ];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert_eq!(
        display,
        Display::Translated {
            text: "uno".to_owned(),
            engine: EngineId::new("iris:hy-mt2-1.8b").unwrap()
        }
    );
}

#[test]
fn highest_tier_wins_when_active_engine_has_no_translation() {
    let translations = vec![
        stored(
            key(
                SOURCE,
                "iris:opus-mt-en-es",
                en_es(),
                1,
                GlossaryHash::empty(),
            ),
            "básico",
            Some(Tier::Basic),
            5,
        ),
        stored(
            key(SOURCE, "iris:hy-mt2-7b", en_es(), 1, GlossaryHash::empty()),
            "alto",
            Some(Tier::High),
            1,
        ),
        stored(
            key(
                SOURCE,
                "external:lmstudio:qwen",
                en_es(),
                1,
                GlossaryHash::empty(),
            ),
            "externo",
            None,
            9,
        ),
    ];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert_eq!(
        display,
        Display::Translated {
            text: "alto".to_owned(),
            engine: EngineId::new("iris:hy-mt2-7b").unwrap()
        }
    );
}

#[test]
fn newest_translation_breaks_ties_between_equal_tiers() {
    let translations = vec![
        stored(
            key(
                SOURCE,
                "external:lmstudio:a",
                en_es(),
                1,
                GlossaryHash::empty(),
            ),
            "viejo",
            None,
            1,
        ),
        stored(
            key(
                SOURCE,
                "external:ollama:b",
                en_es(),
                1,
                GlossaryHash::empty(),
            ),
            "nuevo",
            None,
            7,
        ),
    ];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert_eq!(
        display,
        Display::Translated {
            text: "nuevo".to_owned(),
            engine: EngineId::new("external:ollama:b").unwrap()
        }
    );
}

#[test]
fn translation_is_stale_when_prompt_version_changed() {
    let translations = vec![stored(
        key(
            SOURCE,
            "iris:hy-mt2-1.8b",
            en_es(),
            0,
            GlossaryHash::empty(),
        ),
        "viejo",
        Some(Tier::Medium),
        1,
    )];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert_eq!(
        display,
        Display::Stale {
            text: "viejo".to_owned(),
            engine: EngineId::new("iris:hy-mt2-1.8b").unwrap()
        }
    );
}

#[test]
fn translation_is_stale_when_applied_glossary_changed() {
    let glossary = Glossary::new(en_es(), vec![term("writes", "escrituras")]);
    let old_hash = glossary.applied_to(SOURCE).hash();
    let translations = vec![stored(
        key(SOURCE, "iris:hy-mt2-1.8b", en_es(), 1, old_hash),
        "viejo",
        Some(Tier::Medium),
        1,
    )];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert!(matches!(display, Display::Stale { .. }));
}

#[test]
fn translation_for_another_language_pair_is_ignored() {
    let translations = vec![stored(
        key(
            SOURCE,
            "iris:hy-mt2-1.8b",
            en_en(),
            1,
            GlossaryHash::empty(),
        ),
        "same",
        Some(Tier::Medium),
        1,
    )];
    assert_eq!(
        select_display(&expectation(SOURCE), None, &translations),
        Display::Source
    );
}

#[test]
fn current_translation_beats_newer_stale_one() {
    let translations = vec![
        stored(
            key(SOURCE, "iris:hy-mt2-7b", en_es(), 0, GlossaryHash::empty()),
            "viejo",
            Some(Tier::High),
            9,
        ),
        stored(
            key(
                SOURCE,
                "iris:opus-mt-en-es",
                en_es(),
                1,
                GlossaryHash::empty(),
            ),
            "vigente",
            Some(Tier::Basic),
            1,
        ),
    ];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert_eq!(
        display,
        Display::Translated {
            text: "vigente".to_owned(),
            engine: EngineId::new("iris:opus-mt-en-es").unwrap()
        }
    );
}

#[test]
fn source_text_is_shown_without_translations() {
    assert_eq!(
        select_display(&expectation(SOURCE), None, &[]),
        Display::Source
    );
}

#[test]
fn priorities_order_visible_manual_ahead_background() {
    assert!(Priority::Visible > Priority::Manual);
    assert!(Priority::Manual > Priority::Ahead);
    assert!(Priority::Ahead > Priority::Background);
}

#[test]
fn visible_section_gets_visible_priority() {
    assert_eq!(
        priority_for_section(42, 42, 5, false),
        Some(Priority::Visible)
    );
}

#[test]
fn sections_within_look_ahead_get_ahead_priority() {
    assert_eq!(
        priority_for_section(43, 42, 5, false),
        Some(Priority::Ahead)
    );
    assert_eq!(
        priority_for_section(47, 42, 5, false),
        Some(Priority::Ahead)
    );
}

#[test]
fn sections_outside_window_wait_unless_translating_everything() {
    assert_eq!(priority_for_section(48, 42, 5, false), None);
    assert_eq!(priority_for_section(41, 42, 5, false), None);
    assert_eq!(
        priority_for_section(48, 42, 5, true),
        Some(Priority::Background)
    );
}

#[test]
fn jobs_outside_the_new_window_become_obsolete_except_manual() {
    assert!(is_obsolete(
        &Job::new(1, 43, 0, Priority::Ahead),
        100,
        5,
        false
    ));
    assert!(!is_obsolete(
        &Job::new(2, 43, 0, Priority::Manual),
        100,
        5,
        false
    ));
    assert!(!is_obsolete(
        &Job::new(3, 101, 0, Priority::Ahead),
        100,
        5,
        false
    ));
}

#[test]
fn jobs_sort_by_priority_then_distance_then_reading_order() {
    let mut jobs = vec![
        Job::new(1, 44, 0, Priority::Ahead),
        Job::new(2, 43, 1, Priority::Ahead),
        Job::new(3, 43, 0, Priority::Ahead),
        Job::new(4, 90, 0, Priority::Manual),
        Job::new(5, 42, 3, Priority::Visible),
    ];
    sort_jobs(&mut jobs, 42);
    let order: Vec<u64> = jobs.iter().map(|job| job.block_id).collect();
    assert_eq!(order, vec![5, 4, 3, 2, 1]);
}

#[test]
fn loopback_hosts_are_always_allowed() {
    for host in ["localhost", "127.0.0.1", "127.8.9.1", "::1", "[::1]"] {
        assert_eq!(check_endpoint_host(host, false), Ok(()), "{host}");
    }
}

#[test]
fn lan_hosts_need_explicit_permission() {
    for host in [
        "192.168.1.20",
        "10.0.0.5",
        "172.16.4.2",
        "studio.local",
        "fd00::1",
    ] {
        assert!(
            matches!(
                check_endpoint_host(host, false),
                Err(PrivacyError::LanHostNotAllowed { .. })
            ),
            "{host}"
        );
        assert_eq!(check_endpoint_host(host, true), Ok(()), "{host}");
    }
}

#[test]
fn public_hosts_are_never_allowed() {
    for host in ["8.8.8.8", "api.example.com", "2001:4860::8888"] {
        assert!(
            matches!(
                check_endpoint_host(host, true),
                Err(PrivacyError::PublicHostNotAllowed { .. })
            ),
            "{host}"
        );
    }
}

#[test]
fn fallback_prefers_sidecar_then_basic() {
    let available = vec![
        engine("external:lmstudio:qwen", EngineKind::External, None),
        engine("iris:opus-mt-en-es", EngineKind::Basic, Some(Tier::Basic)),
        engine("iris:hy-mt2-1.8b", EngineKind::Sidecar, Some(Tier::Medium)),
    ];
    let failed = EngineId::new("external:lmstudio:qwen").unwrap();
    assert_eq!(
        next_fallback(&failed, &available),
        Some(EngineId::new("iris:hy-mt2-1.8b").unwrap())
    );
}

#[test]
fn fallback_skips_the_failed_engine() {
    let available = vec![
        engine("iris:hy-mt2-1.8b", EngineKind::Sidecar, Some(Tier::Medium)),
        engine("iris:opus-mt-en-es", EngineKind::Basic, Some(Tier::Basic)),
    ];
    let failed = EngineId::new("iris:hy-mt2-1.8b").unwrap();
    assert_eq!(
        next_fallback(&failed, &available),
        Some(EngineId::new("iris:opus-mt-en-es").unwrap())
    );
}

#[test]
fn no_fallback_when_nothing_else_is_available() {
    let available = vec![engine("external:ollama:x", EngineKind::External, None)];
    let failed = EngineId::new("external:ollama:x").unwrap();
    assert_eq!(next_fallback(&failed, &available), None);
}

#[test]
fn engine_id_rejects_blank_values() {
    assert!(EngineId::new("").is_err());
    assert!(EngineId::new("  ").is_err());
}

#[test]
fn detects_english_and_spanish_from_reliable_samples() {
    use iris_domain::language::detect;
    let english = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
    let spanish = "Un motor de almacenamiento guarda los datos en disco y responde a las consultas con rapidez, incluso si la máquina se reinicia.";
    assert_eq!(
        detect(english).map(|code| code.as_str().to_owned()),
        Some("en".to_owned())
    );
    assert_eq!(
        detect(spanish).map(|code| code.as_str().to_owned()),
        Some("es".to_owned())
    );
}

#[test]
fn detection_gives_up_on_unreliable_samples() {
    assert_eq!(iris_domain::language::detect("ok 42"), None);
}

#[test]
fn empty_output_is_not_plausible() {
    use iris_domain::translation::is_plausible;
    assert!(!is_plausible(
        "Writes are fast and reads are slow.",
        "   ",
        &en_es()
    ));
}

#[test]
fn much_shorter_output_is_not_plausible() {
    use iris_domain::translation::is_plausible;
    let source =
        "A storage engine keeps data on disk and answers queries quickly, even after a crash.";
    assert!(!is_plausible(source, "Un motor.", &en_es()));
}

#[test]
fn output_still_in_source_language_is_not_plausible() {
    use iris_domain::translation::is_plausible;
    let source = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
    assert!(!is_plausible(source, source, &en_es()));
}

#[test]
fn proper_translation_is_plausible() {
    use iris_domain::translation::is_plausible;
    let source = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
    let output = "Un motor de almacenamiento guarda los datos en disco y responde a las consultas con rapidez, incluso si la máquina se reinicia de forma inesperada.";
    assert!(is_plausible(source, output, &en_es()));
}

#[test]
fn short_labels_are_plausible_even_if_brief() {
    use iris_domain::translation::is_plausible;
    assert!(is_plausible("Chapter 3", "Capítulo 3", &en_es()));
}

#[test]
fn each_engine_is_judged_against_its_own_prompt_version() {
    let mut expectation = expectation(SOURCE);
    expectation.prompt_versions.insert(
        EngineId::new("iris:opus-mt-en-es").unwrap(),
        PromptVersion(7),
    );
    let translations = vec![stored(
        key(
            SOURCE,
            "iris:opus-mt-en-es",
            en_es(),
            7,
            GlossaryHash::empty(),
        ),
        "básico",
        Some(Tier::Basic),
        1,
    )];
    let display = select_display(&expectation, None, &translations);
    assert_eq!(
        display,
        Display::Translated {
            text: "básico".to_owned(),
            engine: EngineId::new("iris:opus-mt-en-es").unwrap()
        }
    );
}

#[test]
fn translation_from_an_engine_no_longer_configured_stays_current() {
    let translations = vec![stored(
        key(
            SOURCE,
            "external:removed",
            en_es(),
            3,
            GlossaryHash::empty(),
        ),
        "antiguo",
        None,
        1,
    )];
    let display = select_display(&expectation(SOURCE), None, &translations);
    assert_eq!(
        display,
        Display::Translated {
            text: "antiguo".to_owned(),
            engine: EngineId::new("external:removed").unwrap()
        }
    );
}

#[test]
fn paragraphs_serve_as_translation_context() {
    assert!(iris_domain::document::serves_as_context(
        BlockKind::Paragraph,
        "It was late."
    ));
}

#[test]
fn headings_and_untranslatable_blocks_do_not_serve_as_context() {
    assert!(!iris_domain::document::serves_as_context(
        BlockKind::Heading,
        "Chapter One"
    ));
    assert!(!iris_domain::document::serves_as_context(
        BlockKind::Code,
        "let x = 1;"
    ));
}

#[test]
fn tables_do_not_serve_as_translation_context() {
    let grid = r#"{"header_rows":1,"rows":[[{"text":"Design"},{"text":"Cost"}],[{"text":"Append-only log"},{"text":"Low"}]]}"#;
    assert!(iris_domain::document::is_translatable(
        BlockKind::Table,
        grid
    ));
    assert!(!iris_domain::document::serves_as_context(
        BlockKind::Table,
        grid
    ));
}

#[test]
fn engine_outages_are_transient_failures() {
    use iris_domain::events::FailureReason;
    assert!(FailureReason::EngineUnavailable.is_transient());
    assert!(FailureReason::Timeout.is_transient());
}

#[test]
fn rejected_or_invalid_output_failures_are_not_transient() {
    use iris_domain::events::FailureReason;
    assert!(!FailureReason::InvalidOutput.is_transient());
    assert!(!FailureReason::Rejected.is_transient());
    assert!(!FailureReason::Storage.is_transient());
}

#[test]
fn document_passwords_never_appear_in_debug_output() {
    let password = iris_domain::library::DocumentPassword::new("s3cret-words".to_owned());
    assert_eq!(password.expose(), "s3cret-words");
    assert!(!format!("{password:?}").contains("s3cret"));
}

#[test]
fn provenance_names_the_engine_prompt_and_time_of_the_shown_translation() {
    let translations = vec![stored(
        key(SOURCE, "iris:hy-mt2-7b", en_es(), 1, GlossaryHash::empty()),
        "alto",
        Some(Tier::High),
        1,
    )];
    let provenance =
        iris_domain::translation::select_provenance(&expectation(SOURCE), None, &translations);
    assert_eq!(
        provenance,
        Some(iris_domain::translation::Provenance {
            engine: EngineId::new("iris:hy-mt2-7b").unwrap(),
            prompt_version: PromptVersion(1),
            duration_ms: STORED_DURATION_MS,
        })
    );
}

#[test]
fn user_edits_and_untranslated_blocks_have_no_provenance() {
    let translations = vec![stored(
        key(SOURCE, "iris:hy-mt2-7b", en_es(), 1, GlossaryHash::empty()),
        "alto",
        Some(Tier::High),
        1,
    )];
    let edit = UserEdit {
        text: "mío".to_owned(),
        edited_at: Timestamp(2),
    };
    assert_eq!(
        iris_domain::translation::select_provenance(
            &expectation(SOURCE),
            Some(&edit),
            &translations
        ),
        None
    );
    assert_eq!(
        iris_domain::translation::select_provenance(&expectation(SOURCE), None, &[]),
        None
    );
}

#[test]
fn render_width_below_minimum_is_raised_to_minimum() {
    use iris_domain::library::{MIN_RENDER_WIDTH_PX, clamp_render_width};
    assert_eq!(clamp_render_width(0), MIN_RENDER_WIDTH_PX);
    assert_eq!(
        clamp_render_width(MIN_RENDER_WIDTH_PX - 1),
        MIN_RENDER_WIDTH_PX
    );
}

#[test]
fn render_width_above_maximum_is_lowered_to_maximum() {
    use iris_domain::library::{MAX_RENDER_WIDTH_PX, clamp_render_width};
    assert_eq!(clamp_render_width(u32::MAX), MAX_RENDER_WIDTH_PX);
    assert_eq!(
        clamp_render_width(MAX_RENDER_WIDTH_PX + 1),
        MAX_RENDER_WIDTH_PX
    );
}

#[test]
fn render_width_within_bounds_is_kept() {
    use iris_domain::library::{MAX_RENDER_WIDTH_PX, MIN_RENDER_WIDTH_PX, clamp_render_width};
    const REQUESTED: u32 = 800;
    assert_eq!(clamp_render_width(REQUESTED), REQUESTED);
    assert_eq!(clamp_render_width(MIN_RENDER_WIDTH_PX), MIN_RENDER_WIDTH_PX);
    assert_eq!(clamp_render_width(MAX_RENDER_WIDTH_PX), MAX_RENDER_WIDTH_PX);
}
