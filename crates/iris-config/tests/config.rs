#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use iris_config::{
    Config, ConfigError, EngineConfig, EngineOrigin, ModelSettings, PromptStyle, load, save,
};
use iris_domain::language::LanguageCode;

fn scratch() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    (dir, path)
}

#[test]
fn missing_file_gives_defaults() {
    let (_dir, path) = scratch();
    let config = load(&path).unwrap();
    assert_eq!(config, Config::default());
    assert_eq!(config.language.target, LanguageCode::parse("es").unwrap());
    assert_eq!(config.translation.look_ahead, 5);
    assert_eq!(config.engine, None);
    assert!(!config.privacy.allow_lan);
}

#[test]
fn saved_config_round_trips() {
    let (_dir, path) = scratch();
    let mut config = Config {
        engine: Some(EngineConfig {
            origin: EngineOrigin::Sidecar,
            base_url: None,
            model: "Hy-MT2-1.8B-Q4_K_M".to_owned(),
            gguf_path: Some(PathBuf::from("/models/Hy-MT2-1.8B-Q4_K_M.gguf")),
            prompt_style: PromptStyle::HyMt,
            gpu_layers: 0,
            context_size: 4096,
        }),
        ..Config::default()
    };
    config.advanced.developer_mode = true;
    save(&path, &config).unwrap();
    assert_eq!(load(&path).unwrap(), config);
}

#[test]
fn partial_file_fills_missing_keys_with_defaults() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[translation]\nlook_ahead = 2\n").unwrap();
    let config = load(&path).unwrap();
    assert_eq!(config.translation.look_ahead, 2);
    assert_eq!(config.language, Config::default().language);
}

#[test]
fn invalid_toml_is_a_typed_error() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[translation\nlook_ahead = ").unwrap();
    assert!(matches!(load(&path), Err(ConfigError::Invalid { .. })));
}

#[test]
fn invalid_language_code_is_a_typed_error() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[language]\ntarget = \"spanish\"\n").unwrap();
    assert!(matches!(load(&path), Err(ConfigError::Invalid { .. })));
}

#[test]
fn saving_creates_parent_directories() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("config.toml");
    save(&path, &Config::default()).unwrap();
    assert_eq!(load(&path).unwrap(), Config::default());
}

#[test]
fn tilde_paths_expand_to_the_home_directory() {
    use iris_config::resolve_user_path;
    let home = PathBuf::from("/home/reader");
    assert_eq!(
        resolve_user_path("~/models/a.gguf", &home),
        PathBuf::from("/home/reader/models/a.gguf")
    );
    assert_eq!(resolve_user_path("~", &home), home);
}

#[test]
fn other_paths_are_kept_trimmed() {
    use iris_config::resolve_user_path;
    let home = PathBuf::from("/home/reader");
    assert_eq!(
        resolve_user_path("  /models/a.gguf ", &home),
        PathBuf::from("/models/a.gguf")
    );
    assert_eq!(
        resolve_user_path("~other/a.gguf", &home),
        PathBuf::from("~other/a.gguf")
    );
}

#[test]
fn appearance_defaults_to_system_theme_medium_text_and_system_ui_language() {
    use iris_config::{TextSize, ThemeSetting};
    let config = Config::default();
    assert_eq!(config.appearance.theme, ThemeSetting::System);
    assert_eq!(config.appearance.text_size, TextSize::Medium);
    assert_eq!(config.language.ui, None);
}

#[test]
fn appearance_and_ui_language_round_trip() {
    use iris_config::{TextSize, ThemeSetting};
    let (_dir, path) = scratch();
    let mut config = Config::default();
    config.appearance.theme = ThemeSetting::Sepia;
    config.appearance.text_size = TextSize::ExtraLarge;
    config.language.ui = Some(LanguageCode::parse("en").unwrap());
    save(&path, &config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("theme = \"sepia\""));
    assert!(text.contains("text_size = \"extra_large\""));
    assert_eq!(load(&path).unwrap(), config);
}

const LEGACY_ENGINE: &str = "[engine]\norigin = \"lm_studio\"\nbase_url = \"http://127.0.0.1:1234\"\nmodel = \"hy-mt\"\nprompt_style = \"hy_mt\"\ngpu_layers = 0\ncontext_size = 4096\n";

#[test]
fn new_installs_start_with_onboarding_and_no_preferred_model() {
    let (_dir, path) = scratch();
    let config = load(&path).unwrap();
    assert!(!config.onboarding_done);
    assert_eq!(config.models.preferred, None);
}

#[test]
fn existing_config_with_an_engine_skips_onboarding() {
    let (_dir, path) = scratch();
    std::fs::write(&path, LEGACY_ENGINE).unwrap();
    let config = load(&path).unwrap();
    assert!(config.engine.is_some());
    assert!(config.onboarding_done);
}

#[test]
fn existing_config_without_an_engine_still_onboards() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[translation]\nlook_ahead = 2\n").unwrap();
    assert!(!load(&path).unwrap().onboarding_done);
}

#[test]
fn explicit_onboarding_flag_is_respected() {
    let (_dir, path) = scratch();
    std::fs::write(&path, format!("onboarding_done = false\n{LEGACY_ENGINE}")).unwrap();
    assert!(!load(&path).unwrap().onboarding_done);
}

#[test]
fn preferred_model_and_onboarding_round_trip() {
    let (_dir, path) = scratch();
    let config = Config {
        onboarding_done: true,
        models: ModelSettings {
            preferred: Some("hy-mt2-1.8b-q4-k-m".to_owned()),
        },
        ..Config::default()
    };
    save(&path, &config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("preferred = \"hy-mt2-1.8b-q4-k-m\""));
    assert_eq!(load(&path).unwrap(), config);
}

#[test]
fn identical_configs_need_nothing_reapplied() {
    let config = Config::default();
    assert_eq!(
        iris_config::ConfigChanges::between(&config, &config.clone()),
        iris_config::ConfigChanges::default()
    );
    assert!(iris_config::ConfigChanges::between(&config, &config).is_empty());
}

#[test]
fn engine_language_privacy_and_models_changes_restart_the_engine() {
    let base = Config::default();
    let mut target = base.clone();
    target.language.target = LanguageCode::parse("fr").unwrap();
    let mut lan = base.clone();
    lan.privacy.allow_lan = true;
    let mut preferred = base.clone();
    preferred.models.preferred = Some("hy-mt2-1.8b-q4-k-m".into());
    let mut engine = base.clone();
    engine.engine = Some(EngineConfig {
        origin: EngineOrigin::LmStudio,
        base_url: Some("http://127.0.0.1:1234/v1".into()),
        model: "qwen".into(),
        gguf_path: None,
        prompt_style: PromptStyle::Generic,
        gpu_layers: 0,
        context_size: EngineConfig::DEFAULT_CONTEXT_SIZE,
    });
    for changed in [&target, &lan, &preferred, &engine] {
        let changes = iris_config::ConfigChanges::between(&base, changed);
        assert!(changes.engine, "{changed:?}");
    }
    assert!(iris_config::ConfigChanges::between(&base, &target).language);
}

#[test]
fn appearance_and_developer_mode_changes_only_refresh_the_interface() {
    let base = Config::default();
    let mut appearance = base.clone();
    appearance.appearance.theme = iris_config::ThemeSetting::Dark;
    let mut developer = base.clone();
    developer.advanced.developer_mode = true;
    for changed in [&appearance, &developer] {
        let changes = iris_config::ConfigChanges::between(&base, changed);
        assert!(changes.interface);
        assert!(!changes.engine);
        assert!(!changes.language);
    }
}
