#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use iris_app::models::{
    DownloadOutcome, ModelError, ModelManager, ModelServices, ModelState, ModelStatus,
};
use iris_domain::engine::Tier;
use iris_domain::events::DomainEvent;
use iris_domain::hardware::HardwareProfile;
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::models::{
    Cancellation, CatalogEntry, DownloadFailure, LanguageCoverage, ModelFormat, ModelId,
    ModelLicense, ModelLocation, ModelProgress, ModelRole, ModelStoreError,
};
use iris_domain::ports::{EventSink, HardwareProbe, ModelStore, ProgressSink};
use tokio::sync::{Notify, oneshot};

const GB: u64 = 1_000_000_000;
const BASIC_ID: &str = "opus-mt-en-es";
const MEDIUM_ID: &str = "hy-mt2-1.8b-q4-k-m";
const MAX_ID: &str = "hy-mt2-7b-q8-0";
const MEDIUM_SIZE: u64 = 1_000_000;
const PROGRESS_TICKS: u64 = 1_000;
const MAX_THROTTLED_PROGRESS_EVENTS: usize = 3;
const WAIT: Duration = Duration::from_secs(5);

#[derive(Clone)]
enum Script {
    Complete,
    Fail(DownloadFailure),
    WaitForCancel,
}

struct FakeStore {
    entries: Vec<CatalogEntry>,
    installed: Mutex<HashSet<ModelId>>,
    partial: HashMap<ModelId, u64>,
    scripts: HashMap<ModelId, Script>,
    started: Arc<Notify>,
}

#[async_trait]
impl ModelStore for FakeStore {
    fn catalog(&self) -> Vec<CatalogEntry> {
        self.entries.clone()
    }

    async fn installed(&self) -> Vec<ModelId> {
        let installed = self.installed.lock().unwrap();
        self.entries
            .iter()
            .map(|entry| entry.id.clone())
            .filter(|id| installed.contains(id))
            .collect()
    }

    async fn downloaded_bytes(&self, id: &ModelId) -> u64 {
        self.partial.get(id).copied().unwrap_or(0)
    }

    async fn download(
        &self,
        id: &ModelId,
        cancel: &Cancellation,
        progress: ProgressSink<'_>,
    ) -> Result<(), ModelStoreError> {
        let total = self
            .entries
            .iter()
            .find(|entry| &entry.id == id)
            .map(|entry| entry.size_bytes)
            .ok_or(DownloadFailure::UnknownModel)?;
        match self.scripts.get(id).cloned().unwrap_or(Script::Complete) {
            Script::Complete => {
                for tick in 1..=PROGRESS_TICKS {
                    progress(ModelProgress {
                        downloaded_bytes: total * tick / PROGRESS_TICKS,
                        total_bytes: total,
                    });
                }
                self.installed.lock().unwrap().insert(id.clone());
                Ok(())
            }
            Script::Fail(failure) => Err(ModelStoreError::Failed(failure)),
            Script::WaitForCancel => {
                let (sender, receiver) = oneshot::channel::<()>();
                cancel.on_cancel(move || {
                    let _ = sender.send(());
                });
                progress(ModelProgress {
                    downloaded_bytes: total / 2,
                    total_bytes: total,
                });
                self.started.notify_one();
                let _ = receiver.await;
                Err(ModelStoreError::Cancelled)
            }
        }
    }

    async fn remove(&self, id: &ModelId) -> Result<(), DownloadFailure> {
        self.installed.lock().unwrap().remove(id);
        Ok(())
    }

    async fn location(&self, id: &ModelId) -> Option<ModelLocation> {
        self.installed
            .lock()
            .unwrap()
            .contains(id)
            .then(|| ModelLocation {
                dir: PathBuf::from("/models").join(id.as_str()),
                main_file: PathBuf::from("/models").join(id.as_str()).join("weights"),
            })
    }
}

struct FixedHardware(HardwareProfile);

impl HardwareProbe for FixedHardware {
    fn profile(&self) -> HardwareProfile {
        self.0.clone()
    }
}

#[derive(Default)]
struct RecordingSink {
    events: Mutex<Vec<DomainEvent>>,
}

impl EventSink for RecordingSink {
    fn emit(&self, event: DomainEvent) {
        self.events.lock().unwrap().push(event);
    }
}

impl RecordingSink {
    fn all(&self) -> Vec<DomainEvent> {
        self.events.lock().unwrap().clone()
    }
}

fn id(raw: &str) -> ModelId {
    ModelId::new(raw).unwrap()
}

fn en_es() -> LanguagePair {
    LanguagePair::new(
        LanguageCode::parse("en").unwrap(),
        LanguageCode::parse("es").unwrap(),
    )
}

fn entry(raw: &str, tier: Tier, format: ModelFormat, size: u64) -> CatalogEntry {
    CatalogEntry {
        id: id(raw),
        display_name: raw.to_owned(),
        tier,
        role: ModelRole::Primary,
        format,
        license: ModelLicense::Apache2,
        languages: match format {
            ModelFormat::OpusMt => LanguageCoverage::Pairs(vec![en_es()]),
            ModelFormat::Gguf => LanguageCoverage::Multilingual,
        },
        size_bytes: size,
    }
}

fn laptop() -> HardwareProfile {
    HardwareProfile {
        total_ram_bytes: 16 * GB,
        available_ram_bytes: 10 * GB,
        cpu_logical_cores: 8,
        gpu: None,
        free_disk_bytes: Some(200 * GB),
    }
}

struct Harness {
    manager: ModelManager,
    events: Arc<RecordingSink>,
    store: Arc<FakeStore>,
}

fn harness(scripts: &[(&str, Script)], installed: &[&str], partial: &[(&str, u64)]) -> Harness {
    let store = Arc::new(FakeStore {
        entries: vec![
            entry(BASIC_ID, Tier::Basic, ModelFormat::OpusMt, 300),
            entry(MEDIUM_ID, Tier::Medium, ModelFormat::Gguf, MEDIUM_SIZE),
            entry(MAX_ID, Tier::Max, ModelFormat::Gguf, 8 * GB),
        ],
        installed: Mutex::new(installed.iter().map(|raw| id(raw)).collect()),
        partial: partial
            .iter()
            .map(|(raw, bytes)| (id(raw), *bytes))
            .collect(),
        scripts: scripts
            .iter()
            .map(|(raw, script)| (id(raw), script.clone()))
            .collect(),
        started: Arc::new(Notify::new()),
    });
    let events = Arc::new(RecordingSink::default());
    let manager = ModelManager::new(ModelServices {
        store: store.clone(),
        hardware: Arc::new(FixedHardware(laptop())),
        events: events.clone(),
    });
    Harness {
        manager,
        events,
        store,
    }
}

fn status<'a>(models: &'a [ModelStatus], raw: &str) -> &'a ModelStatus {
    models
        .iter()
        .find(|status| status.entry.id == id(raw))
        .unwrap()
}

#[tokio::test]
async fn overview_combines_catalog_install_state_and_hardware_fit() {
    let harness = harness(&[], &[BASIC_ID], &[(MEDIUM_ID, 400)]);
    let overview = harness.manager.overview().await;
    assert_eq!(overview.hardware, laptop());
    assert_eq!(overview.recommendation.recommended, Some(Tier::Medium));
    assert_eq!(overview.models.len(), 3);
    let basic = status(&overview.models, BASIC_ID);
    assert_eq!(basic.state, ModelState::Installed);
    assert!(basic.fits);
    assert!(!basic.recommended);
    let medium = status(&overview.models, MEDIUM_ID);
    assert_eq!(
        medium.state,
        ModelState::Partial {
            downloaded_bytes: 400
        }
    );
    assert!(medium.fits);
    assert!(medium.recommended);
    let max = status(&overview.models, MAX_ID);
    assert_eq!(max.state, ModelState::Available);
    assert!(!max.fits);
}

#[tokio::test]
async fn download_emits_throttled_progress_then_installed() {
    let harness = harness(&[], &[], &[]);
    let task = harness.manager.download(&id(MEDIUM_ID)).unwrap();
    assert_eq!(task.finished().await, DownloadOutcome::Installed);
    let events = harness.events.all();
    let progress: Vec<(u64, u64)> = events
        .iter()
        .filter_map(|event| match event {
            DomainEvent::ModelDownloadProgress {
                model,
                downloaded_bytes,
                total_bytes,
            } if model == &id(MEDIUM_ID) => Some((*downloaded_bytes, *total_bytes)),
            _ => None,
        })
        .collect();
    assert!(!progress.is_empty());
    assert!(progress.len() <= MAX_THROTTLED_PROGRESS_EVENTS);
    assert_eq!(progress.last(), Some(&(MEDIUM_SIZE, MEDIUM_SIZE)));
    assert_eq!(
        events.last(),
        Some(&DomainEvent::ModelInstalled {
            model: id(MEDIUM_ID)
        })
    );
    let overview = harness.manager.overview().await;
    assert_eq!(
        status(&overview.models, MEDIUM_ID).state,
        ModelState::Installed
    );
}

#[tokio::test]
async fn failed_download_emits_a_typed_reason() {
    let harness = harness(
        &[(MEDIUM_ID, Script::Fail(DownloadFailure::Network))],
        &[],
        &[],
    );
    let task = harness.manager.download(&id(MEDIUM_ID)).unwrap();
    assert_eq!(
        task.finished().await,
        DownloadOutcome::Failed(DownloadFailure::Network)
    );
    assert_eq!(
        harness.events.all().last(),
        Some(&DomainEvent::ModelDownloadFailed {
            model: id(MEDIUM_ID),
            reason: DownloadFailure::Network
        })
    );
    let overview = harness.manager.overview().await;
    assert_eq!(
        status(&overview.models, MEDIUM_ID).state,
        ModelState::Available
    );
}

#[tokio::test]
async fn cancel_stops_a_running_download() {
    let harness = harness(&[(MEDIUM_ID, Script::WaitForCancel)], &[], &[]);
    let started = harness.store.started.clone();
    let waiting = started.notified();
    let task = harness.manager.download(&id(MEDIUM_ID)).unwrap();
    tokio::time::timeout(WAIT, waiting).await.unwrap();
    let overview = harness.manager.overview().await;
    assert_eq!(
        status(&overview.models, MEDIUM_ID).state,
        ModelState::Downloading {
            downloaded_bytes: MEDIUM_SIZE / 2,
            total_bytes: MEDIUM_SIZE
        }
    );
    assert!(harness.manager.cancel(&id(MEDIUM_ID)));
    assert_eq!(
        tokio::time::timeout(WAIT, task.finished()).await.unwrap(),
        DownloadOutcome::Cancelled
    );
    assert_eq!(
        harness.events.all().last(),
        Some(&DomainEvent::ModelDownloadCancelled {
            model: id(MEDIUM_ID)
        })
    );
    assert!(!harness.manager.cancel(&id(MEDIUM_ID)));
}

#[tokio::test]
async fn a_model_downloads_only_once_at_a_time() {
    let harness = harness(&[(MEDIUM_ID, Script::WaitForCancel)], &[], &[]);
    let _task = harness.manager.download(&id(MEDIUM_ID)).unwrap();
    assert_eq!(
        harness.manager.download(&id(MEDIUM_ID)).err(),
        Some(ModelError::AlreadyDownloading)
    );
    harness.manager.cancel(&id(MEDIUM_ID));
}

#[tokio::test]
async fn unknown_models_are_rejected() {
    let harness = harness(&[], &[], &[]);
    assert_eq!(
        harness.manager.download(&id("missing")).err(),
        Some(ModelError::UnknownModel)
    );
    assert_eq!(
        harness.manager.remove(&id("missing")).await,
        Err(ModelError::UnknownModel)
    );
}

#[tokio::test]
async fn remove_uninstalls_a_model() {
    let harness = harness(&[], &[BASIC_ID], &[]);
    harness.manager.remove(&id(BASIC_ID)).await.unwrap();
    let overview = harness.manager.overview().await;
    assert_eq!(
        status(&overview.models, BASIC_ID).state,
        ModelState::Available
    );
    assert_eq!(harness.manager.location(&id(BASIC_ID)).await, None);
}

#[tokio::test]
async fn remove_is_refused_while_downloading() {
    let harness = harness(&[(MEDIUM_ID, Script::WaitForCancel)], &[], &[]);
    let _task = harness.manager.download(&id(MEDIUM_ID)).unwrap();
    assert_eq!(
        harness.manager.remove(&id(MEDIUM_ID)).await,
        Err(ModelError::Busy)
    );
    harness.manager.cancel(&id(MEDIUM_ID));
}

#[tokio::test]
async fn installed_entries_and_location_reflect_the_store() {
    let harness = harness(&[], &[BASIC_ID], &[]);
    let installed = harness.manager.installed_entries().await;
    assert_eq!(
        installed
            .iter()
            .map(|entry| entry.id.clone())
            .collect::<Vec<_>>(),
        vec![id(BASIC_ID)]
    );
    assert_eq!(
        harness.manager.location(&id(BASIC_ID)).await.map(|l| l.dir),
        Some(PathBuf::from("/models").join(BASIC_ID))
    );
    assert_eq!(
        harness
            .manager
            .entry(&id(MEDIUM_ID))
            .map(|entry| entry.tier),
        Some(Tier::Medium)
    );
}
