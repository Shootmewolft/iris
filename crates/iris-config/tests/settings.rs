#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use iris_config::{
    Acceleration, Config, ConfigChanges, ConfigError, EngineConfig, EngineOrigin, ImageCacheLimit,
    LaunchParams, OcrEngineChoice, OcrFlagBelow, PromptStyle, SkipKind, SourceLanguage, load, save,
};
use iris_domain::language::LanguageCode;

fn scratch() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    (dir, path)
}

fn code(raw: &str) -> LanguageCode {
    LanguageCode::parse(raw).unwrap()
}

const CURRENT_USER_FILE: &str = "onboarding_done = true\n\n[language]\ntarget = \"es\"\nfallback_source = \"en\"\n\n[engine]\norigin = \"sidecar\"\nmodel = \"Hy-MT2-1.8B-Q4_K_M\"\ngguf_path = \"/models/Hy-MT2-1.8B-Q4_K_M.gguf\"\nprompt_style = \"hy_mt\"\ngpu_layers = 0\ncontext_size = 4096\n";

fn sidecar_engine(gpu_layers: u32, context_size: u32) -> EngineConfig {
    EngineConfig {
        origin: EngineOrigin::Sidecar,
        base_url: None,
        model: "m".to_owned(),
        gguf_path: Some(PathBuf::from("/m.gguf")),
        prompt_style: PromptStyle::Generic,
        gpu_layers,
        context_size,
    }
}

#[test]
fn new_sections_default_to_todays_behavior() {
    let config = Config::default();
    assert_eq!(config.language.source, SourceLanguage::Auto);
    assert_eq!(config.storage.database, None);
    assert_eq!(config.storage.models_dir, None);
    assert_eq!(config.runtime.acceleration, Acceleration::Auto);
    assert_eq!(config.runtime.gpu_layers, None);
    assert_eq!(config.runtime.context_size, None);
    assert_eq!(config.runtime.threads, None);
    assert_eq!(config.runtime.temperature, None);
    assert_eq!(config.runtime.unload_after_min, None);
    assert_eq!(config.translation.context_paragraphs, 1);
    assert_eq!(
        config.translation.skip,
        vec![
            SkipKind::Code,
            SkipKind::Formula,
            SkipKind::Urls,
            SkipKind::Bibliography
        ]
    );
    assert_eq!(config.translation.instructions, None);
    assert_eq!(config.ocr.dpi, 300);
    assert_eq!(config.ocr.engine, OcrEngineChoice::Ocrs);
    assert_eq!(config.ocr.flag_below, OcrFlagBelow::Below70);
}

#[test]
fn ocr_flag_threshold_is_a_fraction_of_full_confidence() {
    assert!((OcrFlagBelow::Below70.fraction() - 0.70).abs() < f32::EPSILON);
    assert!((OcrFlagBelow::Below85.fraction() - 0.85).abs() < f32::EPSILON);
}

#[test]
fn ocr_engine_and_flag_threshold_load_from_snake_case_names() {
    let (_dir, path) = scratch();
    std::fs::write(
        &path,
        "[ocr]\nengine = \"tesseract\"\nflag_below = \"below85\"\n",
    )
    .unwrap();
    let config = load(&path).unwrap();
    assert_eq!(config.ocr.engine, OcrEngineChoice::Tesseract);
    assert_eq!(config.ocr.flag_below, OcrFlagBelow::Below85);
    assert_eq!(config.ocr.dpi, 300);
}

#[test]
fn an_unknown_ocr_engine_is_a_typed_error() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[ocr]\nengine = \"system\"\n").unwrap();
    assert!(matches!(load(&path), Err(ConfigError::Invalid { .. })));
}

#[test]
fn the_current_user_file_shape_still_loads() {
    let (_dir, path) = scratch();
    std::fs::write(&path, CURRENT_USER_FILE).unwrap();
    let config = load(&path).unwrap();
    let engine = config.engine.clone().unwrap();
    assert_eq!(engine.origin, EngineOrigin::Sidecar);
    assert_eq!(engine.context_size, 4096);
    assert_eq!(config.language.fallback_source, code("en"));
    assert_eq!(config.language.source, SourceLanguage::Auto);
    assert_eq!(config.runtime, Config::default().runtime);
    assert!(config.onboarding_done);
}

#[test]
fn source_language_is_auto_or_a_fixed_code() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[language]\nsource = \"auto\"\n").unwrap();
    assert_eq!(load(&path).unwrap().language.source, SourceLanguage::Auto);
    std::fs::write(&path, "[language]\nsource = \"fr\"\n").unwrap();
    assert_eq!(
        load(&path).unwrap().language.source,
        SourceLanguage::Fixed(code("fr"))
    );
}

#[test]
fn an_invalid_source_language_is_a_typed_error() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "[language]\nsource = \"french\"\n").unwrap();
    assert!(matches!(load(&path), Err(ConfigError::Invalid { .. })));
}

#[test]
fn every_new_setting_round_trips() {
    let (_dir, path) = scratch();
    let mut config = Config::default();
    config.language.source = SourceLanguage::Fixed(code("en"));
    config.storage.database = Some(PathBuf::from("/data/library.db"));
    config.storage.models_dir = Some(PathBuf::from("/data/models"));
    config.runtime.acceleration = Acceleration::Cpu;
    config.runtime.gpu_layers = Some(32);
    config.runtime.context_size = Some(8192);
    config.runtime.threads = Some(8);
    config.runtime.temperature = Some(0.2);
    config.runtime.unload_after_min = Some(10);
    config.translation.context_paragraphs = 2;
    config.translation.skip = vec![SkipKind::Code];
    config.translation.instructions = Some("Glossary: {glossary}\nContext: {context}".to_owned());
    config.ocr.dpi = 400;
    config.ocr.engine = OcrEngineChoice::Tesseract;
    config.ocr.flag_below = OcrFlagBelow::Below85;
    save(&path, &config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("source = \"en\""), "{text}");
    assert!(text.contains("acceleration = \"cpu\""), "{text}");
    assert!(text.contains("temperature = 0.2\n"), "{text}");
    assert!(text.contains("skip = [\"code\"]"), "{text}");
    assert!(text.contains("dpi = 400"), "{text}");
    assert!(text.contains("engine = \"tesseract\""), "{text}");
    assert!(text.contains("flag_below = \"below85\""), "{text}");
    assert_eq!(load(&path).unwrap(), config);
}

#[test]
fn a_user_comment_and_key_order_survive_a_save() {
    let (_dir, path) = scratch();
    let original = "# my reading setup\n[translation]\n# keep it short\nlook_ahead = 2\n\n[language]\ntarget = \"es\" # spanish\n";
    std::fs::write(&path, original).unwrap();
    let mut config = load(&path).unwrap();
    config.translation.look_ahead = 7;
    save(&path, &config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("# my reading setup\n[translation]\n# keep it short\nlook_ahead = 7\n"),
        "{text}"
    );
    assert!(text.contains("target = \"es\" # spanish"), "{text}");
    assert!(
        text.find("[translation]").unwrap() < text.find("[language]").unwrap(),
        "{text}"
    );
    assert_eq!(load(&path).unwrap(), config);
}

#[test]
fn clearing_an_optional_setting_removes_its_key() {
    let (_dir, path) = scratch();
    let mut config = Config::default();
    config.runtime.gpu_layers = Some(20);
    save(&path, &config).unwrap();
    config.runtime.gpu_layers = None;
    save(&path, &config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("gpu_layers"), "{text}");
    assert_eq!(load(&path).unwrap(), config);
}

#[test]
fn out_of_range_values_are_refused_on_save() {
    let (_dir, path) = scratch();
    let cases: [fn(&mut Config); 6] = [
        |config| config.ocr.dpi = 250,
        |config| config.runtime.threads = Some(0),
        |config| config.runtime.temperature = Some(2.5),
        |config| config.runtime.unload_after_min = Some(0),
        |config| config.translation.context_paragraphs = 9,
        |config| config.runtime.context_size = Some(16),
    ];
    for change in cases {
        let mut config = Config::default();
        change(&mut config);
        assert_eq!(save(&path, &config), Err(ConfigError::OutOfRange));
        assert!(!path.exists());
    }
}

#[test]
fn runtime_and_instruction_changes_rebuild_the_engine() {
    let base = Config::default();
    let mut threads = base.clone();
    threads.runtime.threads = Some(4);
    let mut instructions = base.clone();
    instructions.translation.instructions = Some("{glossary} {context}".to_owned());
    let mut reader_request = base.clone();
    reader_request.translation.reader_request = Some("Use a formal register.".to_owned());
    for changed in [&threads, &instructions, &reader_request] {
        let changes = ConfigChanges::between(&base, changed);
        assert!(changes.runtime, "{changed:?}");
        assert!(!changes.interface);
    }
}

#[test]
fn pacing_and_skip_changes_only_touch_translation() {
    let base = Config::default();
    let mut look_ahead = base.clone();
    look_ahead.translation.look_ahead = 2;
    let mut context = base.clone();
    context.translation.context_paragraphs = 3;
    let mut skip = base.clone();
    skip.translation.skip = Vec::new();
    for changed in [&look_ahead, &context, &skip] {
        let changes = ConfigChanges::between(&base, changed);
        assert!(changes.translation);
        assert!(!changes.runtime);
        assert!(!changes.engine);
    }
}

#[test]
fn ocr_and_source_language_changes_are_reported() {
    let base = Config::default();
    let mut dpi = base.clone();
    dpi.ocr.dpi = 400;
    assert!(ConfigChanges::between(&base, &dpi).ocr);
    let mut engine = base.clone();
    engine.ocr.engine = OcrEngineChoice::Tesseract;
    assert!(ConfigChanges::between(&base, &engine).ocr);
    let mut flag = base.clone();
    flag.ocr.flag_below = OcrFlagBelow::Below85;
    assert!(ConfigChanges::between(&base, &flag).ocr);
    let mut source = base.clone();
    source.language.source = SourceLanguage::Fixed(code("en"));
    assert!(ConfigChanges::between(&base, &source).language);
}

#[test]
fn cpu_only_never_offloads_layers() {
    let mut config = Config::default();
    config.runtime.acceleration = Acceleration::Cpu;
    config.runtime.gpu_layers = Some(32);
    assert_eq!(config.runtime.launch(true, None).gpu_layers, 0);
}

#[test]
fn forced_gpu_offloads_everything_even_when_no_gpu_was_detected() {
    let mut config = Config::default();
    config.runtime.acceleration = Acceleration::Gpu;
    assert_eq!(
        config.runtime.launch(false, None).gpu_layers,
        LaunchParams::ALL_GPU_LAYERS
    );
}

#[test]
fn cuda_offloads_everything_like_a_forced_gpu() {
    let mut config = Config::default();
    config.runtime.acceleration = Acceleration::Cuda;
    assert_eq!(
        config.runtime.launch(false, None).gpu_layers,
        LaunchParams::ALL_GPU_LAYERS
    );
}

#[test]
fn cuda_is_written_to_the_file_by_name() {
    let mut config = Config::default();
    config.runtime.acceleration = Acceleration::Cuda;
    let text = toml::to_string(&config).unwrap();
    assert!(text.contains("acceleration = \"cuda\""));
    let parsed: Config = toml::from_str(&text).unwrap();
    assert_eq!(parsed.runtime.acceleration, Acceleration::Cuda);
}

#[test]
fn forced_gpu_keeps_an_explicit_layer_count() {
    let mut config = Config::default();
    config.runtime.acceleration = Acceleration::Gpu;
    config.runtime.gpu_layers = Some(20);
    assert_eq!(config.runtime.launch(false, None).gpu_layers, 20);
}

#[test]
fn forced_gpu_is_written_as_gpu() {
    let (_dir, path) = scratch();
    let mut config = Config::default();
    config.runtime.acceleration = Acceleration::Gpu;
    save(&path, &config).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("acceleration = \"gpu\""), "{text}");
}

#[test]
fn automatic_offloads_everything_only_when_a_gpu_exists() {
    let config = Config::default();
    assert_eq!(
        config.runtime.launch(true, None).gpu_layers,
        LaunchParams::ALL_GPU_LAYERS
    );
    assert_eq!(config.runtime.launch(false, None).gpu_layers, 0);
}

#[test]
fn an_explicit_layer_count_and_context_apply_to_every_sidecar() {
    let mut config = Config::default();
    config.runtime.gpu_layers = Some(32);
    config.runtime.context_size = Some(8192);
    config.runtime.threads = Some(6);
    let engine = sidecar_engine(0, 4096);
    for launch in [
        config.runtime.launch(true, None),
        config.runtime.launch(true, Some(&engine)),
    ] {
        assert_eq!(launch.gpu_layers, 32);
        assert_eq!(launch.context_size, 8192);
        assert_eq!(launch.threads, Some(6));
    }
}

#[test]
fn a_custom_engine_keeps_its_own_values_when_runtime_is_unset() {
    let config = Config::default();
    let launch = config.runtime.launch(true, Some(&sidecar_engine(12, 2048)));
    assert_eq!(launch.gpu_layers, 12);
    assert_eq!(launch.context_size, 2048);
    let catalog = config.runtime.launch(true, None);
    assert_eq!(catalog.context_size, EngineConfig::DEFAULT_CONTEXT_SIZE);
    assert_eq!(catalog.threads, None);
}

#[test]
fn storage_locations_fall_back_to_the_defaults_and_expand_the_home_folder() {
    let home = PathBuf::from("/home/reader");
    let default = PathBuf::from("/data/library.db");
    let mut config = Config::default();
    assert_eq!(config.storage.database_or(&default, Some(&home)), default);
    config.storage.database = Some(PathBuf::from("~/Books/library.db"));
    assert_eq!(
        config.storage.database_or(&default, Some(&home)),
        PathBuf::from("/home/reader/Books/library.db")
    );
    config.storage.models_dir = Some(PathBuf::from("/ai/models"));
    assert_eq!(
        config
            .storage
            .models_dir_or(&PathBuf::from("/data/models"), Some(&home)),
        PathBuf::from("/ai/models")
    );
}

#[test]
fn the_image_cache_holds_up_to_five_gigabytes_unless_told_otherwise() {
    let config = Config::default();
    assert_eq!(config.storage.image_cache, ImageCacheLimit::FiveGb);
    assert_eq!(ImageCacheLimit::FiveGb.bytes(), Some(5_000_000_000));
    assert_eq!(ImageCacheLimit::TwoGb.bytes(), Some(2_000_000_000));
    assert_eq!(ImageCacheLimit::Unlimited.bytes(), None);
}

#[test]
fn an_unlimited_image_cache_is_read_from_the_file() {
    let config: Config = toml::from_str("[storage]\nimage_cache = \"unlimited\"\n").unwrap();
    assert_eq!(config.storage.image_cache, ImageCacheLimit::Unlimited);
}
