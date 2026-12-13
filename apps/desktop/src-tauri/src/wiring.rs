use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use iris_app::models::{DownloadOutcome, ModelManager, ModelServices};
use iris_app::{Iris, ReaderSettings, Services};
use iris_config::{
    Acceleration, Config, ConfigChanges, EngineConfig, EngineOrigin, LaunchParams, OcrEngineChoice,
    PromptStyle, SkipKind, SourceLanguage,
};
use iris_domain::document::SkipPolicy;
use iris_domain::engine::{EngineId, EngineKind};
use iris_domain::language::LanguagePair;
use iris_domain::models::{
    CatalogEntry, ModelFormat, ModelId, StartupEngine, basic_fallback, choose_startup_engine,
};
use iris_domain::ports::{Clock, OcrEngine, TranslationEngine};
use iris_domain::translation::Timestamp;
use iris_engines::OpusMtEngine;
use iris_engines::on_demand::OnDemandEngine;
use iris_engines::openai::{OpenAiCompatibleEngine, OpenAiEngineConfig};
use iris_engines::prompt::{PromptOverrides, PromptProfile};
use iris_engines::sidecar::{LlamaSidecar, RunningSidecar, SidecarConfig, SidecarLauncher};
use iris_formats::FormatSource;
use iris_hardware::SystemHardware;
use iris_models::catalog::Catalog;
use iris_models::download::{DownloadOrigin, Downloader};
use iris_models::store::CatalogStore;
use iris_pdf::PdfiumSource;
use iris_store::SqliteStore;
use tauri::{AppHandle, Manager};
use tauri_specta::Event;
use tokio::sync::Mutex;

use crate::dto::{EngineOriginDto, EnginePhaseDto, EngineStatusDto};
use crate::error::{CommandResult, ErrorCode};
use crate::events::{ConfigFileChanged, EngineStatusChanged, SettingsChanged, TauriEventSink};
use crate::sources::RoutingSource;

const ENGINE_RECOVERY_INTERVAL: Duration = Duration::from_secs(3);
const CONFIG_POLL_INTERVAL: Duration = Duration::from_secs(2);
const DATABASE_FILE: &str = "library.db";
const CONFIG_FILE: &str = "config.toml";
const RESTORE_STAGING_DIR: &str = "restore-pending";
const SIDECAR_LOG_FILE: &str = "llama-server.log";
const PDFIUM_RESOURCE_DIR: &str = "pdfium";
const SIDECAR_RESOURCE_DIR: &str = "binaries";
const CUDA_SIDECAR_RESOURCE_DIR: &str = "binaries-cuda";
const NVIDIA_DRIVER_MARKER_LINUX: &str = "/proc/driver/nvidia/version";
const NVIDIA_DRIVER_LIBRARY_WINDOWS: &str = "System32\\nvcuda.dll";
const WINDOWS_ROOT_ENV: &str = "SystemRoot";
const SAMPLES_RESOURCE_DIR: &str = "samples";
const SAMPLE_BOOK_FILE: &str = "the-strange-case-of-dr-jekyll-and-mr-hyde.epub";
const SIDECAR_BINARY: &str = if cfg!(windows) {
    "llama-server.exe"
} else {
    "llama-server"
};
const SIDECAR_BINARY_ENV: &str = "IRIS_LLAMA_SERVER";
const EXTERNAL_ID_PREFIX: &str = "external";
const ENGINE_ID_SEPARATOR: &str = ":";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(180);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
const MODELS_DIR: &str = "models";
const IMAGE_CACHE_DIR: &str = "pages";
const HY_MT_MODEL_PREFIX: &str = "hy-mt";
const DATABASE_MOVE_PENDING_FILE: &str = "database-move.toml";
const SECONDS_PER_MINUTE: u64 = 60;

type SidecarEngine = OnDemandEngine<SidecarLauncher>;
type BuiltEngine = (Arc<dyn TranslationEngine>, Option<Arc<SidecarEngine>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExternalOrigin {
    LmStudio,
    Ollama,
    Custom,
}

impl ExternalOrigin {
    fn slug(self) -> &'static str {
        match self {
            Self::LmStudio => "lmstudio",
            Self::Ollama => "ollama",
            Self::Custom => "custom",
        }
    }
}

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or_default();
        Timestamp(i64::try_from(seconds).unwrap_or(i64::MAX))
    }
}

pub struct EngineRuntime {
    pub phase: EnginePhaseDto,
    pub engine_id: Option<EngineId>,
    pub catalog_model: Option<ModelId>,
    pub basic_fallback: bool,
    sidecar: Option<Arc<SidecarEngine>>,
}

enum EnginePlan {
    Catalog(ModelId),
    Configured(EngineConfig),
}

pub struct AppState {
    pub iris: Iris,
    pub models: ModelManager,
    pub config: Mutex<Config>,
    pub engine: Mutex<EngineRuntime>,
    config_path: PathBuf,
    log_dir: PathBuf,
    sidecar_binary: PathBuf,
    cuda_binary: Option<PathBuf>,
    store: Arc<SqliteStore>,
    restore_staging: PathBuf,
    pub exporter: Arc<dyn iris_domain::ports::Exporter>,
    pub writer: Arc<dyn iris_domain::ports::DocumentWriter>,
    pub ocr_models_dir: PathBuf,
    pub storage: StorageLocations,
    ocr_source: Arc<iris_app::ocr::OcrSource>,
    ocr_engines: OcrEngines,
    page_cache: Arc<iris_store::image_cache::CachedRenderer>,
    database_move_pending: PathBuf,
}

pub(crate) struct OcrEngines {
    ocrs: Arc<iris_ocr::OcrsEngine>,
    tesseract: Arc<iris_ocr::TesseractEngine>,
}

impl OcrEngines {
    fn selected(&self, choice: OcrEngineChoice) -> Arc<dyn OcrEngine> {
        match choice {
            OcrEngineChoice::Ocrs => self.ocrs.clone(),
            OcrEngineChoice::Tesseract => self.tesseract.clone(),
        }
    }

    fn tesseract_available(&self) -> bool {
        self.tesseract.is_available()
    }
}

pub struct StorageLocations {
    pub database: PathBuf,
    pub models: PathBuf,
    pub home: Option<PathBuf>,
    pub sample_book: PathBuf,
}

pub fn build(app: &AppHandle) -> anyhow::Result<AppState> {
    let paths = app.path();
    let config_dir = paths.app_config_dir().context("config dir")?;
    let data_dir = paths.app_data_dir().context("data dir")?;
    let log_dir = paths.app_log_dir().context("log dir")?;
    let cache_dir = paths.app_cache_dir().context("cache dir")?;
    let resource_dir = paths.resource_dir().context("resource dir")?;
    std::fs::create_dir_all(&data_dir).context("create data dir")?;
    std::fs::create_dir_all(&log_dir).context("create log dir")?;
    let config_path = config_dir.join(CONFIG_FILE);
    let home = paths.home_dir().ok();
    let default_database = data_dir.join(DATABASE_FILE);
    let configured = iris_config::load(&config_path).map_err(|error| anyhow::anyhow!("{error}"))?;
    let restore_target = configured
        .storage
        .database_or(&default_database, home.as_deref());
    let restore_staging = data_dir.join(RESTORE_STAGING_DIR);
    iris_store::backup::apply_staged_restore(&restore_staging, &restore_target, &config_path)
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    let mut config = iris_config::load(&config_path).map_err(|error| anyhow::anyhow!("{error}"))?;
    let database_move_pending = data_dir.join(DATABASE_MOVE_PENDING_FILE);
    apply_database_move(&database_move_pending, &config_path, &mut config);
    let database_path = config
        .storage
        .database_or(&default_database, home.as_deref());
    let store =
        Arc::new(SqliteStore::open(&database_path).map_err(|error| anyhow::anyhow!("{error}"))?);
    let pdfium_dir =
        iris_pdf::env_library_dir().unwrap_or_else(|| resource_dir.join(PDFIUM_RESOURCE_DIR));
    let pdfium =
        Arc::new(PdfiumSource::new(&pdfium_dir).map_err(|error| anyhow::anyhow!("{error}"))?);
    let routing = Arc::new(RoutingSource::new(
        pdfium,
        Arc::new(FormatSource::new()),
        iris_formats::supported_extensions(),
    ));
    let sidecar_binary = std::env::var_os(SIDECAR_BINARY_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| resource_dir.join(SIDECAR_RESOURCE_DIR).join(SIDECAR_BINARY));
    let cuda_binary = Some(
        resource_dir
            .join(CUDA_SIDECAR_RESOURCE_DIR)
            .join(SIDECAR_BINARY),
    )
    .filter(|path| path.is_file() && nvidia_driver_present());
    let models_dir = config
        .storage
        .models_dir_or(&data_dir.join(MODELS_DIR), home.as_deref());
    let storage = StorageLocations {
        database: database_path.clone(),
        models: models_dir.clone(),
        home,
        sample_book: resource_dir
            .join(SAMPLES_RESOURCE_DIR)
            .join(SAMPLE_BOOK_FILE),
    };
    let page_cache = Arc::new(iris_store::image_cache::CachedRenderer::new(
        routing.clone(),
        cache_dir.join(IMAGE_CACHE_DIR),
        config.storage.image_cache.bytes(),
    ));
    let ocr_models_dir = models_dir.clone();
    let ocr_engines = OcrEngines {
        ocrs: Arc::new(iris_ocr::OcrsEngine::new(
            iris_models::ocr_pack::OcrPack::dir(&models_dir),
        )),
        tesseract: Arc::new(iris_ocr::TesseractEngine::new(iris_ocr::TESSERACT_PROGRAM)),
    };
    let source = Arc::new(iris_app::ocr::OcrSource::new(
        routing.clone(),
        page_cache.clone(),
        ocr_engines.selected(config.ocr.engine),
        config.ocr.dpi,
    ));
    source.set_language(fixed_source(&config));
    let ocr_source = source.clone();
    let catalog = Catalog::embedded().map_err(|error| anyhow::anyhow!("{error}"))?;
    let downloader = Downloader::new(DownloadOrigin::hugging_face())
        .map_err(|error| anyhow::anyhow!("{error}"))?;
    let models = ModelManager::new(ModelServices {
        store: Arc::new(CatalogStore::new(catalog, downloader, models_dir.clone())),
        hardware: Arc::new(SystemHardware::new(models_dir)),
        events: Arc::new(TauriEventSink { app: app.clone() }),
    });
    let backup_store = store.clone();
    let services = Services {
        renderer: page_cache.clone(),
        source,
        documents: store.clone(),
        translations: store.clone(),
        glossary: store.clone(),
        events: Arc::new(TauriEventSink { app: app.clone() }),
        clock: Arc::new(SystemClock),
        notes: store.clone(),
        search: store.clone(),
        background: store.clone(),
    };
    let settings = ReaderSettings {
        recovery_interval: ENGINE_RECOVERY_INTERVAL,
        look_ahead: config.translation.look_ahead,
        default_target: config.language.target.clone(),
        fallback_source: config.language.fallback_source.clone(),
    };
    let iris = tauri::async_runtime::block_on(async { Iris::start(services, settings) });
    iris.set_fixed_source(fixed_source(&config));
    iris.set_context_paragraphs(config.translation.context_paragraphs);
    iris.set_skip_policy(skip_policy(&config));
    iris.set_ocr_flag_below(config.ocr.flag_below.fraction());
    Ok(AppState {
        iris,
        models,
        config: Mutex::new(config),
        engine: Mutex::new(EngineRuntime {
            phase: EnginePhaseDto::NotConfigured,
            engine_id: None,
            catalog_model: None,
            basic_fallback: false,
            sidecar: None,
        }),
        config_path,
        log_dir,
        sidecar_binary,
        cuda_binary,
        store: backup_store,
        restore_staging,
        exporter: Arc::new(iris_export::FileExporter::new(Arc::new(SystemClock))),
        writer: Arc::new(iris_formats::FormatWriter::new()),
        ocr_models_dir,
        storage,
        ocr_source,
        ocr_engines,
        page_cache,
        database_move_pending,
    })
}

fn apply_database_move(pending: &Path, config_path: &Path, config: &mut Config) {
    let moved = iris_config::relocation::apply_database_move(pending, |candidate| {
        SqliteStore::open(candidate).is_ok()
    });
    let Ok(Some(target)) = moved else {
        return;
    };
    let mut relocated = config.clone();
    relocated.storage.database = Some(target);
    if iris_config::save(config_path, &relocated).is_ok() {
        *config = relocated;
        let _ = iris_config::relocation::finish_database_move(pending);
    }
}

fn fixed_source(config: &Config) -> Option<iris_domain::language::LanguageCode> {
    match &config.language.source {
        SourceLanguage::Auto => None,
        SourceLanguage::Fixed(code) => Some(code.clone()),
    }
}

fn server_binary_for(acceleration: Acceleration, standard: &Path, cuda: Option<&Path>) -> PathBuf {
    match (acceleration, cuda) {
        (Acceleration::Cuda, Some(cuda)) => cuda.to_path_buf(),
        _ => standard.to_path_buf(),
    }
}

fn nvidia_driver_present() -> bool {
    if cfg!(target_os = "linux") {
        Path::new(NVIDIA_DRIVER_MARKER_LINUX).exists()
    } else if cfg!(windows) {
        std::env::var_os(WINDOWS_ROOT_ENV).is_some_and(|root| {
            PathBuf::from(root)
                .join(NVIDIA_DRIVER_LIBRARY_WINDOWS)
                .is_file()
        })
    } else {
        false
    }
}

fn skip_policy(config: &Config) -> SkipPolicy {
    let skipped = &config.translation.skip;
    SkipPolicy {
        code: skipped.contains(&SkipKind::Code),
        formula: skipped.contains(&SkipKind::Formula),
        reference: skipped.contains(&SkipKind::Bibliography),
        urls: skipped.contains(&SkipKind::Urls),
    }
}

impl AppState {
    pub fn tesseract_available(&self) -> bool {
        self.ocr_engines.tesseract_available()
    }

    pub fn cuda_available(&self) -> bool {
        self.cuda_binary.is_some()
    }

    pub async fn create_backup(&self, archive: PathBuf) -> CommandResult<()> {
        let store = self.store.clone();
        let config = self.config_path.clone();
        tokio::task::spawn_blocking(move || {
            iris_store::backup::create_backup(&store, &config, &archive)
        })
        .await
        .map_err(|_| ErrorCode::Internal)??;
        Ok(())
    }

    pub async fn stage_restore(&self, archive: PathBuf) -> CommandResult<()> {
        let staging = self.restore_staging.clone();
        tokio::task::spawn_blocking(move || iris_store::backup::stage_restore(&archive, &staging))
            .await
            .map_err(|_| ErrorCode::Internal)??;
        Ok(())
    }

    pub async fn save_config(&self, config: &Config) -> CommandResult<()> {
        let mut current = self.config.lock().await;
        iris_config::save(&self.config_path, config)?;
        *current = config.clone();
        Ok(())
    }

    pub async fn status(&self) -> EngineStatusDto {
        let has_gpu = self.models.hardware().await.gpu.is_some();
        let config = self.config.lock().await;
        let runtime = self.engine.lock().await;
        let catalog = runtime
            .catalog_model
            .as_ref()
            .and_then(|id| self.models.entry(id));
        let (origin, model) = match &catalog {
            Some(entry) => (catalog_origin(entry), Some(entry.display_name.clone())),
            None => (
                config.engine.as_ref().map(|engine| engine.origin.into()),
                config.engine.as_ref().map(|engine| engine.model.clone()),
            ),
        };
        let device = match &catalog {
            Some(entry) => Some(crate::dto_reader::catalog_device(entry.format, has_gpu)),
            None => config
                .engine
                .as_ref()
                .and_then(crate::dto_reader::configured_device),
        };
        EngineStatusDto {
            phase: runtime.phase,
            origin,
            engine_id: runtime.engine_id.as_ref().map(|id| id.as_str().to_owned()),
            model,
            tier: catalog.as_ref().map(|entry| entry.tier.into()),
            device,
            target_lang: config.language.target.as_str().to_owned(),
            developer_mode: config.advanced.developer_mode,
            basic_fallback: runtime.basic_fallback,
        }
    }

    pub async fn apply_engine(&self, app: &AppHandle) -> CommandResult<EngineStatusDto> {
        let config = self.config.lock().await.clone();
        let choice = self.startup_choice(&config).await;
        let mut runtime = self.engine.lock().await;
        if let Some(previous) = runtime.sidecar.take() {
            previous.shutdown().await;
        }
        runtime.engine_id = None;
        runtime.catalog_model = None;
        runtime.basic_fallback = false;
        let plan = match (choice, config.engine.clone()) {
            (StartupEngine::Catalog(id), _) => EnginePlan::Catalog(id),
            (StartupEngine::Configured, Some(engine_config)) => {
                EnginePlan::Configured(engine_config)
            }
            (StartupEngine::Configured, None) => {
                runtime.phase = EnginePhaseDto::NotConfigured;
                drop(runtime);
                return Ok(self.announce(app).await);
            }
        };
        runtime.phase = EnginePhaseDto::Starting;
        drop(runtime);
        self.announce(app).await;
        let built = match &plan {
            EnginePlan::Catalog(id) => self.build_catalog_engine(id, &config).await,
            EnginePlan::Configured(engine_config) => {
                self.build_engine(engine_config, &config).await
            }
        };
        let fallback = match &built {
            Ok(_) => self.basic_fallback_engine(&plan, &config).await,
            Err(_) => None,
        };
        let mut runtime = self.engine.lock().await;
        match built {
            Ok((engine, sidecar)) => {
                let id = engine.descriptor().id.clone();
                runtime.sidecar = sidecar;
                runtime.engine_id = Some(id.clone());
                runtime.catalog_model = match plan {
                    EnginePlan::Catalog(model) => Some(model),
                    EnginePlan::Configured(_) => None,
                };
                runtime.phase = EnginePhaseDto::Ready;
                runtime.basic_fallback = fallback.is_some();
                drop(runtime);
                let engines = std::iter::once(engine).chain(fallback).collect();
                self.iris.set_engines(engines, id).await;
                Ok(self.announce(app).await)
            }
            Err(error) => {
                runtime.phase = EnginePhaseDto::Failed;
                drop(runtime);
                self.announce(app).await;
                Err(error)
            }
        }
    }

    pub async fn watch_config(&self, app: &AppHandle) {
        let mut seen = modified_at(&self.config_path);
        loop {
            tokio::time::sleep(CONFIG_POLL_INTERVAL).await;
            let current = modified_at(&self.config_path);
            if current == seen {
                continue;
            }
            seen = current;
            let _ = ConfigFileChanged.emit(app);
            if let Ok(reloaded) = iris_config::load(&self.config_path) {
                self.apply_reloaded(app, reloaded).await;
            }
        }
    }

    async fn apply_reloaded(&self, app: &AppHandle, reloaded: Config) {
        let previous = {
            let mut config = self.config.lock().await;
            std::mem::replace(&mut *config, reloaded.clone())
        };
        self.apply_changes(app, &previous, &reloaded).await;
    }

    pub async fn update_config(&self, app: &AppHandle, next: Config) -> CommandResult<()> {
        let previous = self.config.lock().await.clone();
        self.save_config(&next).await?;
        self.apply_changes(app, &previous, &next).await;
        Ok(())
    }

    async fn apply_changes(&self, app: &AppHandle, previous: &Config, next: &Config) {
        if previous.storage.image_cache != next.storage.image_cache {
            self.page_cache.set_limit(next.storage.image_cache.bytes());
        }
        let changes = ConfigChanges::between(previous, next);
        if changes.is_empty() {
            return;
        }
        if changes.language {
            self.iris.set_default_target(next.language.target.clone());
            self.iris.set_fixed_source(fixed_source(next));
            self.ocr_source.set_language(fixed_source(next));
        }
        if changes.translation {
            self.iris
                .set_context_paragraphs(next.translation.context_paragraphs);
            self.iris.set_look_ahead(next.translation.look_ahead);
            self.iris.set_skip_policy(skip_policy(next));
        }
        if changes.ocr {
            self.ocr_source.set_dpi(next.ocr.dpi);
            self.ocr_source
                .set_engine(self.ocr_engines.selected(next.ocr.engine));
            self.iris.set_ocr_flag_below(next.ocr.flag_below.fraction());
        }
        if changes.runtime || previous.privacy != next.privacy {
            let _ = self.apply_engine(app).await;
        } else if changes.engine {
            let _ = self.refresh_engine(app).await;
        }
        if changes.interface {
            let _ = SettingsChanged(next.into()).emit(app);
            self.announce(app).await;
        }
    }

    pub async fn stage_database_move(&self, folder: &Path) -> CommandResult<()> {
        let target = folder.join(DATABASE_FILE);
        iris_config::relocation::stage_database_move(
            &self.database_move_pending,
            &self.storage.database,
            &target,
        )
        .map_err(|_| ErrorCode::Storage)?;
        Ok(())
    }

    pub fn pending_database_move(&self) -> Option<PathBuf> {
        iris_config::relocation::pending_database_move(&self.database_move_pending)
            .map(|staged| staged.to)
    }

    pub async fn configured_models_dir(&self) -> PathBuf {
        self.config
            .lock()
            .await
            .storage
            .models_dir_or(&self.storage.models, self.storage.home.as_deref())
    }

    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    pub async fn active_prompt_style(&self) -> Option<PromptStyle> {
        let catalog = self.engine.lock().await.catalog_model.clone();
        match catalog.and_then(|id| self.models.entry(&id)) {
            Some(entry) => match entry.format {
                ModelFormat::Gguf => Some(match catalog_profile(&entry) {
                    PromptProfile::HyMt => PromptStyle::HyMt,
                    PromptProfile::Generic => PromptStyle::Generic,
                }),
                ModelFormat::OpusMt => None,
            },
            None => self
                .config
                .lock()
                .await
                .engine
                .as_ref()
                .map(|engine| engine.prompt_style),
        }
    }

    pub async fn supervise_sidecar(&self) {
        loop {
            tokio::time::sleep(ENGINE_RECOVERY_INTERVAL).await;
            let sidecar = self.engine.lock().await.sidecar.clone();
            if let Some(sidecar) = sidecar {
                sidecar.release_if_unused().await;
            }
        }
    }

    pub async fn shutdown(&self) {
        let sidecar = self.engine.lock().await.sidecar.take();
        if let Some(sidecar) = sidecar {
            sidecar.shutdown().await;
        }
    }

    pub async fn announce(&self, app: &AppHandle) -> EngineStatusDto {
        let status = self.status().await;
        let _ = EngineStatusChanged {
            status: status.clone(),
        }
        .emit(app);
        status
    }

    pub async fn refresh_engine(&self, app: &AppHandle) -> CommandResult<EngineStatusDto> {
        let config = self.config.lock().await.clone();
        let choice = self.startup_choice(&config).await;
        let (current, phase) = {
            let runtime = self.engine.lock().await;
            (runtime.catalog_model.clone(), runtime.phase)
        };
        let switch = match &choice {
            StartupEngine::Catalog(id) => {
                current.as_ref() != Some(id) || phase == EnginePhaseDto::Failed
            }
            StartupEngine::Configured => current.is_some(),
        };
        if switch {
            self.apply_engine(app).await
        } else {
            Ok(self.status().await)
        }
    }

    pub fn start_download(&self, app: &AppHandle, id: &ModelId) -> CommandResult<()> {
        let task = self.models.download(id)?;
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            if task.finished().await == DownloadOutcome::Installed {
                let state = handle.state::<AppState>();
                let _ = state.refresh_engine(&handle).await;
            }
        });
        Ok(())
    }

    pub async fn resume_preferred_download(&self, app: &AppHandle) {
        let preferred = self.preferred_model().await;
        let Some(id) = preferred else {
            return;
        };
        if self.models.location(&id).await.is_none() {
            let _ = self.start_download(app, &id);
        }
    }

    pub async fn remove_model(&self, app: &AppHandle, id: &ModelId) -> CommandResult<()> {
        let was_active = self.engine.lock().await.catalog_model.as_ref() == Some(id);
        if was_active {
            self.release_engine().await;
        }
        let removed = self.models.remove(id).await;
        if was_active {
            let _ = self.apply_engine(app).await;
        }
        Ok(removed?)
    }

    pub async fn set_preferred_model(
        &self,
        app: &AppHandle,
        id: Option<ModelId>,
    ) -> CommandResult<EngineStatusDto> {
        if let Some(model) = &id {
            self.models.entry(model).ok_or(ErrorCode::UnknownModel)?;
        }
        let mut config = self.config.lock().await.clone();
        config.models.preferred = id.map(|model| model.as_str().to_owned());
        self.save_config(&config).await?;
        self.refresh_engine(app).await
    }

    pub async fn complete_onboarding(&self) -> CommandResult<()> {
        let mut config = self.config.lock().await.clone();
        config.onboarding_done = true;
        self.save_config(&config).await
    }

    pub async fn preferred_model(&self) -> Option<ModelId> {
        self.config
            .lock()
            .await
            .models
            .preferred
            .as_deref()
            .and_then(|raw| ModelId::new(raw).ok())
    }

    pub async fn active_model(&self) -> Option<ModelId> {
        self.engine.lock().await.catalog_model.clone()
    }

    pub async fn reading_pair(&self) -> LanguagePair {
        reading_pair(&*self.config.lock().await)
    }

    async fn release_engine(&self) {
        let mut runtime = self.engine.lock().await;
        if let Some(previous) = runtime.sidecar.take() {
            previous.shutdown().await;
        }
        runtime.catalog_model = None;
        runtime.engine_id = None;
        runtime.phase = EnginePhaseDto::NotConfigured;
    }

    async fn startup_choice(&self, config: &Config) -> StartupEngine {
        let preferred = config
            .models
            .preferred
            .as_deref()
            .and_then(|raw| ModelId::new(raw).ok());
        let installed = self.models.installed_entries().await;
        choose_startup_engine(
            preferred.as_ref(),
            &installed,
            &reading_pair(config),
            config.engine.is_some(),
        )
    }

    async fn basic_fallback_engine(
        &self,
        plan: &EnginePlan,
        config: &Config,
    ) -> Option<Arc<dyn TranslationEngine>> {
        let main = match plan {
            EnginePlan::Catalog(model) => Some(model),
            EnginePlan::Configured(_) => None,
        };
        let installed = self.models.installed_entries().await;
        let basic = basic_fallback(main, &installed, &reading_pair(config))?;
        self.build_catalog_engine(&basic, config)
            .await
            .ok()
            .map(|(engine, _)| engine)
    }

    async fn build_catalog_engine(
        &self,
        id: &ModelId,
        settings: &Config,
    ) -> CommandResult<BuiltEngine> {
        let entry = self.models.entry(id).ok_or(ErrorCode::UnknownModel)?;
        let location = self
            .models
            .location(id)
            .await
            .ok_or(ErrorCode::EngineMissingModel)?;
        match entry.format {
            ModelFormat::OpusMt => {
                let engine =
                    OpusMtEngine::new(location.dir).map_err(|_| ErrorCode::EngineMissingModel)?;
                Ok((Arc::new(engine), None))
            }
            ModelFormat::Gguf => {
                let has_gpu = self.models.hardware().await.gpu.is_some();
                let launch = settings.runtime.launch(has_gpu, None);
                self.start_sidecar(
                    location.main_file,
                    launch,
                    catalog_profile(&entry),
                    Some(entry.tier),
                    settings,
                )
                .await
            }
        }
    }

    async fn build_engine(
        &self,
        config: &EngineConfig,
        settings: &Config,
    ) -> CommandResult<BuiltEngine> {
        let profile = prompt_profile(config.prompt_style);
        let allow_lan = settings.privacy.allow_lan;
        let overrides = prompt_overrides(settings);
        match config.origin {
            EngineOrigin::Sidecar => {
                let model_path = config
                    .gguf_path
                    .clone()
                    .ok_or(ErrorCode::EngineMissingModel)?;
                if !model_path.is_file() {
                    return Err(ErrorCode::FileNotFound.into());
                }
                let has_gpu = self.models.hardware().await.gpu.is_some();
                let launch = settings.runtime.launch(has_gpu, Some(config));
                self.start_sidecar(model_path, launch, profile, None, settings)
                    .await
            }
            EngineOrigin::LmStudio => self.external(
                config,
                ExternalOrigin::LmStudio,
                profile,
                allow_lan,
                overrides,
            ),
            EngineOrigin::Ollama => self.external(
                config,
                ExternalOrigin::Ollama,
                profile,
                allow_lan,
                overrides,
            ),
            EngineOrigin::Custom => self.external(
                config,
                ExternalOrigin::Custom,
                profile,
                allow_lan,
                overrides,
            ),
        }
    }

    async fn start_sidecar(
        &self,
        model_path: PathBuf,
        launch: LaunchParams,
        profile: PromptProfile,
        tier: Option<iris_domain::engine::Tier>,
        settings: &Config,
    ) -> CommandResult<BuiltEngine> {
        let config = SidecarConfig {
            server_binary: server_binary_for(
                settings.runtime.acceleration,
                &self.sidecar_binary,
                self.cuda_binary.as_deref(),
            ),
            model_path,
            context_size: launch.context_size,
            gpu_layers: launch.gpu_layers,
            threads: launch.threads,
            log_path: self.log_dir.join(SIDECAR_LOG_FILE),
            startup_timeout: STARTUP_TIMEOUT,
            request_timeout: REQUEST_TIMEOUT,
        };
        let overrides = prompt_overrides(settings);
        let sidecar = LlamaSidecar::start(config.clone()).await?;
        let engine = sidecar
            .engine(profile, tier)?
            .with_overrides(overrides.clone());
        let descriptor = engine.descriptor().clone();
        let prompt_version = engine.prompt_version();
        let idle_after = settings
            .runtime
            .unload_after_min
            .map(|minutes| Duration::from_secs(u64::from(minutes) * SECONDS_PER_MINUTE));
        let on_demand = Arc::new(
            OnDemandEngine::new(
                SidecarLauncher {
                    config,
                    profile,
                    tier,
                    overrides,
                },
                descriptor,
                prompt_version,
                idle_after,
                Arc::new(SystemClock),
            )
            .with_running(RunningSidecar::new(sidecar, engine)),
        );
        Ok((on_demand.clone(), Some(on_demand)))
    }

    fn external(
        &self,
        config: &EngineConfig,
        origin: ExternalOrigin,
        profile: PromptProfile,
        allow_lan: bool,
        overrides: PromptOverrides,
    ) -> CommandResult<BuiltEngine> {
        let base_url = config
            .base_url
            .clone()
            .ok_or(ErrorCode::EngineUnreachable)?;
        let id = EngineId::new(
            &[EXTERNAL_ID_PREFIX, origin.slug(), &config.model].join(ENGINE_ID_SEPARATOR),
        )
        .map_err(|_| ErrorCode::EngineMissingModel)?;
        let engine = OpenAiCompatibleEngine::new(OpenAiEngineConfig {
            id,
            base_url,
            model: config.model.clone(),
            api_key: None,
            kind: EngineKind::External,
            tier: None,
            profile,
            request_timeout: REQUEST_TIMEOUT,
            allow_lan,
        })?
        .with_overrides(overrides);
        Ok((Arc::new(engine), None))
    }
}

fn prompt_overrides(config: &Config) -> PromptOverrides {
    PromptOverrides {
        instructions: config.translation.instructions.clone(),
        temperature: config
            .runtime
            .temperature
            .map(|temperature| temperature as f32),
        reader_request: config.translation.reader_request.clone(),
    }
}

fn reading_pair(config: &Config) -> LanguagePair {
    LanguagePair::new(
        config.language.fallback_source.clone(),
        config.language.target.clone(),
    )
}

fn catalog_profile(entry: &CatalogEntry) -> PromptProfile {
    if entry.id.as_str().starts_with(HY_MT_MODEL_PREFIX) {
        PromptProfile::HyMt
    } else {
        PromptProfile::Generic
    }
}

fn catalog_origin(entry: &CatalogEntry) -> Option<EngineOriginDto> {
    match entry.format {
        ModelFormat::Gguf => Some(EngineOriginDto::Sidecar),
        ModelFormat::OpusMt => None,
    }
}

fn prompt_profile(style: PromptStyle) -> PromptProfile {
    match style {
        PromptStyle::HyMt => PromptProfile::HyMt,
        PromptStyle::Generic => PromptProfile::Generic,
    }
}

fn modified_at(path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

pub fn model_name(path: &Path) -> Option<String> {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use iris_config::{Config, OcrEngineChoice, SkipKind};
    use iris_domain::document::SkipPolicy;
    use iris_domain::ports::OcrEngine;

    use super::{Acceleration, OcrEngines, server_binary_for, skip_policy};
    use std::path::{Path, PathBuf};

    const STANDARD: &str = "/app/binaries/llama-server";
    const CUDA: &str = "/app/binaries-cuda/llama-server";

    #[test]
    fn cuda_acceleration_runs_the_cuda_build_when_it_can() {
        assert_eq!(
            server_binary_for(
                Acceleration::Cuda,
                Path::new(STANDARD),
                Some(Path::new(CUDA))
            ),
            PathBuf::from(CUDA)
        );
    }

    #[test]
    fn cuda_acceleration_falls_back_to_the_standard_build_without_cuda() {
        assert_eq!(
            server_binary_for(Acceleration::Cuda, Path::new(STANDARD), None),
            PathBuf::from(STANDARD)
        );
    }

    #[test]
    fn other_accelerations_keep_the_standard_build() {
        for acceleration in [Acceleration::Auto, Acceleration::Gpu, Acceleration::Cpu] {
            assert_eq!(
                server_binary_for(acceleration, Path::new(STANDARD), Some(Path::new(CUDA))),
                PathBuf::from(STANDARD)
            );
        }
    }

    fn engines() -> OcrEngines {
        OcrEngines {
            ocrs: Arc::new(iris_ocr::OcrsEngine::new("/nonexistent/iris/ocrs")),
            tesseract: Arc::new(iris_ocr::TesseractEngine::new(
                "/nonexistent/iris/tesseract",
            )),
        }
    }

    #[test]
    fn configured_ocr_engine_is_the_one_selected() {
        let engines = engines();
        let ocrs: Arc<dyn OcrEngine> = engines.ocrs.clone();
        let tesseract: Arc<dyn OcrEngine> = engines.tesseract.clone();
        assert!(Arc::ptr_eq(&engines.selected(OcrEngineChoice::Ocrs), &ocrs));
        assert!(Arc::ptr_eq(
            &engines.selected(OcrEngineChoice::Tesseract),
            &tesseract
        ));
    }

    #[test]
    fn default_config_reads_scans_with_ocrs() {
        let engines = engines();
        let ocrs: Arc<dyn OcrEngine> = engines.ocrs.clone();
        assert!(Arc::ptr_eq(
            &engines.selected(Config::default().ocr.engine),
            &ocrs
        ));
    }

    #[test]
    fn tesseract_is_reported_unavailable_when_it_does_not_run() {
        assert!(!engines().tesseract_available());
    }

    #[test]
    fn default_config_skips_code_formulas_and_references() {
        assert_eq!(skip_policy(&Config::default()), SkipPolicy::default());
    }

    #[test]
    fn bibliography_maps_to_references_and_missing_kinds_are_translated() {
        let mut config = Config::default();
        config.translation.skip = vec![SkipKind::Bibliography];
        assert_eq!(
            skip_policy(&config),
            SkipPolicy {
                code: false,
                formula: false,
                reference: true,
                urls: false,
            }
        );
    }
}
