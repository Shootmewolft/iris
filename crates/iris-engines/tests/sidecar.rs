#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iris_domain::engine::EngineKind;
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::ports::{EngineError, RequestKind, TranslateRequest, TranslationEngine};
use iris_engines::openai::{OpenAiCompatibleEngine, OpenAiEngineConfig};
use iris_engines::prompt::PromptProfile;
use iris_engines::sidecar::{LlamaSidecar, SidecarConfig, SidecarError};

const SERVER_BINARY_VAR: &str = "IRIS_LLAMA_SERVER";
const MODEL_VAR: &str = "IRIS_DEV_MODEL";
const DEV_SERVER_BINARY: &str =
    "/home/shoot/.local/share/iris-phase0/bin/llama-b13171/llama-server";
const DEV_MODEL: &str = "/home/shoot/.local/share/iris-phase0/models/Hy-MT2-1.8B-Q4_K_M.gguf";
const CONTEXT_SIZE: u32 = 4096;
const CPU_ONLY: u32 = 0;
const UNAUTHORIZED: u16 = 401;
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);

fn sidecar_config(server_binary: PathBuf, model: PathBuf, log_path: PathBuf) -> SidecarConfig {
    SidecarConfig {
        server_binary,
        model_path: model,
        context_size: CONTEXT_SIZE,
        gpu_layers: CPU_ONLY,
        threads: None,
        log_path,
        startup_timeout: STARTUP_TIMEOUT,
        request_timeout: REQUEST_TIMEOUT,
    }
}

fn path_from_env(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var).map_or_else(|| PathBuf::from(fallback), PathBuf::from)
}

#[tokio::test]
async fn missing_server_binary_fails_to_spawn() {
    let scratch = tempfile::tempdir().unwrap();
    let config = sidecar_config(
        scratch.path().join("missing-llama-server"),
        scratch.path().join("model.gguf"),
        scratch.path().join("sidecar.log"),
    );

    let result = LlamaSidecar::start(config).await;

    assert!(matches!(result, Err(SidecarError::Spawn)));
}

#[cfg(unix)]
#[tokio::test]
async fn server_exiting_before_health_reports_early_exit() {
    let scratch = tempfile::tempdir().unwrap();
    let config = sidecar_config(
        PathBuf::from("/bin/false"),
        scratch.path().join("model.gguf"),
        scratch.path().join("sidecar.log"),
    );

    let result = LlamaSidecar::start(config).await;

    assert!(matches!(result, Err(SidecarError::ExitedEarly)));
    assert!(scratch.path().join("sidecar.log").exists());
}

#[tokio::test]
#[ignore = "launches the real llama-server with a local GGUF model"]
async fn real_sidecar_translates_english_to_spanish() {
    let scratch = tempfile::tempdir().unwrap();
    let log_path = scratch.path().join("llama-server.log");
    let config = sidecar_config(
        path_from_env(SERVER_BINARY_VAR, DEV_SERVER_BINARY),
        path_from_env(MODEL_VAR, DEV_MODEL),
        log_path.clone(),
    );

    let started = Instant::now();
    let sidecar = LlamaSidecar::start(config).await.unwrap();
    let ready_after = started.elapsed();
    let engine = sidecar.engine(PromptProfile::HyMt, None).unwrap();
    assert_eq!(engine.descriptor().kind, EngineKind::Sidecar);
    assert!(engine.is_available().await);

    let request = TranslateRequest {
        text: "The library opens at nine in the morning and closes at sunset.".to_owned(),
        pair: LanguagePair::new(
            LanguageCode::parse("en").unwrap(),
            LanguageCode::parse("es").unwrap(),
        ),
        context: None,
        glossary: Vec::new(),
        kind: RequestKind::Paragraph,
        instruction: None,
    };
    let translate_started = Instant::now();
    let translated = engine.translate(&request).await.unwrap();
    let translate_took = translate_started.elapsed();

    println!("engine id: {}", engine.descriptor().id.as_str());
    println!("port: {}", sidecar.port());
    println!("ready after: {ready_after:?}");
    println!("translation took: {translate_took:?}");
    println!("translation: {translated}");
    assert!(!translated.is_empty());

    let keyless = OpenAiCompatibleEngine::new(OpenAiEngineConfig {
        id: sidecar.engine_id().clone(),
        base_url: sidecar.base_url(),
        model: "any".to_owned(),
        api_key: None,
        kind: EngineKind::Sidecar,
        tier: None,
        profile: PromptProfile::HyMt,
        request_timeout: REQUEST_TIMEOUT,
        allow_lan: false,
    })
    .unwrap();
    assert_eq!(
        keyless.translate(&request).await,
        Err(EngineError::Rejected {
            status: UNAUTHORIZED
        })
    );

    sidecar.shutdown().await.unwrap();
    assert!(!engine.is_available().await);
}
