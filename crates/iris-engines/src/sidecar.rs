use std::fmt::Write as _;
use std::fs::File;
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use iris_domain::engine::{EngineId, EngineKind, Tier};
use iris_domain::ports::{EngineError, TranslationEngine};
use thiserror::Error;
use tokio::process::{Child, Command};
use tokio::time::{Instant, sleep};

use crate::http::{local_client, with_api_key};
use crate::on_demand::Launcher;
use crate::openai::{OpenAiCompatibleEngine, OpenAiEngineConfig};
use crate::prompt::{PromptOverrides, PromptProfile};

pub const SIDECAR_HOST: Ipv4Addr = Ipv4Addr::LOCALHOST;
pub const SIDECAR_ENGINE_ID_PREFIX: &str = "iris";
const ENGINE_ID_SEPARATOR: char = ':';
const ANY_FREE_PORT: u16 = 0;
const API_KEY_BYTES: usize = 32;
const HEX_CHARS_PER_BYTE: usize = 2;
const PARALLEL_SLOTS: u32 = 1;
const HEALTH_PATH: &str = "/health";
const HEALTH_POLL_INTERVAL: Duration = Duration::from_millis(250);
const HEALTH_REQUEST_TIMEOUT: Duration = Duration::from_secs(2);
const ARG_MODEL: &str = "-m";
const ARG_HOST: &str = "--host";
const ARG_PORT: &str = "--port";
const ARG_API_KEY_FILE: &str = "--api-key-file";
const ARG_CONTEXT: &str = "-c";
const ARG_GPU_LAYERS: &str = "-ngl";
const ARG_PARALLEL: &str = "--parallel";
const ARG_THREADS: &str = "-t";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidecarConfig {
    pub server_binary: PathBuf,
    pub model_path: PathBuf,
    pub context_size: u32,
    pub gpu_layers: u32,
    pub threads: Option<u32>,
    pub log_path: PathBuf,
    pub startup_timeout: Duration,
    pub request_timeout: Duration,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SidecarError {
    #[error("model path has no usable file name")]
    InvalidModelPath,
    #[error("could not create the sidecar log file")]
    LogFile,
    #[error("no free loopback port")]
    NoFreePort,
    #[error("could not generate the session key")]
    KeyGeneration,
    #[error("could not write the session key file")]
    KeyFile,
    #[error("could not start llama-server")]
    Spawn,
    #[error("llama-server exited before it was ready")]
    ExitedEarly,
    #[error("llama-server did not become ready in time")]
    StartupTimeout,
    #[error("could not stop llama-server")]
    Shutdown,
    #[error(transparent)]
    Engine(#[from] EngineError),
}

#[derive(Debug)]
pub struct LlamaSidecar {
    child: Child,
    port: u16,
    api_key: String,
    model_name: String,
    engine_id: EngineId,
    request_timeout: Duration,
}

impl LlamaSidecar {
    pub async fn start(config: SidecarConfig) -> Result<Self, SidecarError> {
        let model_name = config
            .model_path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .ok_or(SidecarError::InvalidModelPath)?;
        let engine_id = EngineId::new(&format!(
            "{SIDECAR_ENGINE_ID_PREFIX}{ENGINE_ID_SEPARATOR}{model_name}"
        ))
        .map_err(|_| SidecarError::InvalidModelPath)?;
        let log = File::create(&config.log_path).map_err(|_| SidecarError::LogFile)?;
        let port = free_loopback_port()?;
        let api_key = session_api_key()?;
        let key_file = write_key_file(&api_key)?;
        let mut command = Command::new(&config.server_binary);
        if let Some(threads) = config.threads {
            command.arg(ARG_THREADS).arg(threads.to_string());
        }
        let child = command
            .arg(ARG_MODEL)
            .arg(&config.model_path)
            .arg(ARG_HOST)
            .arg(SIDECAR_HOST.to_string())
            .arg(ARG_PORT)
            .arg(port.to_string())
            .arg(ARG_API_KEY_FILE)
            .arg(key_file.path())
            .arg(ARG_CONTEXT)
            .arg(config.context_size.to_string())
            .arg(ARG_GPU_LAYERS)
            .arg(config.gpu_layers.to_string())
            .arg(ARG_PARALLEL)
            .arg(PARALLEL_SLOTS.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log))
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| SidecarError::Spawn)?;
        let mut sidecar = Self {
            child,
            port,
            api_key,
            model_name,
            engine_id,
            request_timeout: config.request_timeout,
        };
        sidecar.wait_until_healthy(config.startup_timeout).await?;
        drop(key_file);
        Ok(sidecar)
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn base_url(&self) -> String {
        format!("http://{SIDECAR_HOST}:{}", self.port)
    }

    pub fn engine_id(&self) -> &EngineId {
        &self.engine_id
    }

    pub fn engine(
        &self,
        profile: PromptProfile,
        tier: Option<Tier>,
    ) -> Result<OpenAiCompatibleEngine, EngineError> {
        OpenAiCompatibleEngine::new(OpenAiEngineConfig {
            id: self.engine_id.clone(),
            base_url: self.base_url(),
            model: self.model_name.clone(),
            api_key: Some(self.api_key.clone()),
            kind: EngineKind::Sidecar,
            tier,
            profile,
            request_timeout: self.request_timeout,
            allow_lan: false,
        })
    }

    pub fn has_exited(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }

    pub async fn shutdown(mut self) -> Result<(), SidecarError> {
        self.child.kill().await.map_err(|_| SidecarError::Shutdown)
    }

    async fn wait_until_healthy(&mut self, timeout: Duration) -> Result<(), SidecarError> {
        let client = local_client(HEALTH_REQUEST_TIMEOUT)?;
        let url = format!("{}{HEALTH_PATH}", self.base_url());
        let deadline = Instant::now() + timeout;
        loop {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return Err(SidecarError::ExitedEarly);
            }
            let healthy = with_api_key(client.get(&url), Some(&self.api_key))
                .send()
                .await
                .is_ok_and(|response| response.status().is_success());
            if healthy {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(SidecarError::StartupTimeout);
            }
            sleep(HEALTH_POLL_INTERVAL).await;
        }
    }
}

fn free_loopback_port() -> Result<u16, SidecarError> {
    TcpListener::bind(SocketAddrV4::new(SIDECAR_HOST, ANY_FREE_PORT))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|_| SidecarError::NoFreePort)
}

fn session_api_key() -> Result<String, SidecarError> {
    let mut bytes = [0_u8; API_KEY_BYTES];
    getrandom::fill(&mut bytes).map_err(|_| SidecarError::KeyGeneration)?;
    let mut key = String::with_capacity(API_KEY_BYTES * HEX_CHARS_PER_BYTE);
    for byte in bytes {
        let _ = write!(key, "{byte:02x}");
    }
    Ok(key)
}

fn write_key_file(api_key: &str) -> Result<tempfile::NamedTempFile, SidecarError> {
    use std::io::Write;
    let mut file = tempfile::NamedTempFile::new().map_err(|_| SidecarError::KeyFile)?;
    file.write_all(api_key.as_bytes())
        .map_err(|_| SidecarError::KeyFile)?;
    file.flush().map_err(|_| SidecarError::KeyFile)?;
    Ok(file)
}

pub struct SidecarLauncher {
    pub config: SidecarConfig,
    pub profile: PromptProfile,
    pub tier: Option<Tier>,
    pub overrides: PromptOverrides,
}

pub struct RunningSidecar {
    sidecar: LlamaSidecar,
    engine: OpenAiCompatibleEngine,
}

impl RunningSidecar {
    pub fn new(sidecar: LlamaSidecar, engine: OpenAiCompatibleEngine) -> Self {
        Self { sidecar, engine }
    }
}

#[async_trait]
impl Launcher for SidecarLauncher {
    type Running = RunningSidecar;

    async fn launch(&self) -> Result<RunningSidecar, EngineError> {
        let sidecar =
            LlamaSidecar::start(self.config.clone())
                .await
                .map_err(|error| match error {
                    SidecarError::Engine(engine) => engine,
                    _ => EngineError::Unavailable,
                })?;
        let engine = sidecar
            .engine(self.profile, self.tier)?
            .with_overrides(self.overrides.clone());
        Ok(RunningSidecar { sidecar, engine })
    }

    fn engine<'a>(&self, running: &'a RunningSidecar) -> &'a dyn TranslationEngine {
        &running.engine
    }

    fn is_alive(&self, running: &mut RunningSidecar) -> bool {
        !running.sidecar.has_exited()
    }

    async fn stop(&self, running: RunningSidecar) {
        let _ = running.sidecar.shutdown().await;
    }
}
