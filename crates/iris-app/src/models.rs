use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use iris_domain::engine::Tier;
use iris_domain::events::DomainEvent;
use iris_domain::hardware::{HardwareProfile, Recommendation, recommend_tier};
use iris_domain::models::{
    Cancellation, CatalogEntry, DownloadFailure, ModelId, ModelLocation, ModelProgress, ModelRole,
    ModelStoreError,
};
use iris_domain::ports::{EventSink, HardwareProbe, ModelStore};
use thiserror::Error;
use tokio::task::JoinHandle;

pub const PROGRESS_EVENT_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    #[error("model is not in the catalog")]
    UnknownModel,
    #[error("model is already downloading")]
    AlreadyDownloading,
    #[error("model is downloading")]
    Busy,
    #[error(transparent)]
    Failed(#[from] DownloadFailure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelState {
    Available,
    Partial {
        downloaded_bytes: u64,
    },
    Downloading {
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    Installed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelStatus {
    pub entry: CatalogEntry,
    pub state: ModelState,
    pub fits: bool,
    pub recommended: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelsOverview {
    pub hardware: HardwareProfile,
    pub recommendation: Recommendation,
    pub models: Vec<ModelStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadOutcome {
    Installed,
    Failed(DownloadFailure),
    Cancelled,
}

pub struct DownloadTask {
    handle: JoinHandle<DownloadOutcome>,
}

impl DownloadTask {
    pub async fn finished(self) -> DownloadOutcome {
        self.handle
            .await
            .unwrap_or(DownloadOutcome::Failed(DownloadFailure::Storage))
    }
}

pub struct ModelServices {
    pub store: Arc<dyn ModelStore>,
    pub hardware: Arc<dyn HardwareProbe>,
    pub events: Arc<dyn EventSink>,
}

struct ActiveDownload {
    cancel: Cancellation,
    progress: ModelProgress,
}

struct ManagerInner {
    services: ModelServices,
    active: Mutex<HashMap<ModelId, ActiveDownload>>,
}

#[derive(Clone)]
pub struct ModelManager {
    inner: Arc<ManagerInner>,
}

impl ModelManager {
    pub fn new(services: ModelServices) -> Self {
        Self {
            inner: Arc::new(ManagerInner {
                services,
                active: Mutex::new(HashMap::new()),
            }),
        }
    }

    pub fn catalog(&self) -> Vec<CatalogEntry> {
        self.inner.services.store.catalog()
    }

    pub fn entry(&self, id: &ModelId) -> Option<CatalogEntry> {
        self.catalog().into_iter().find(|entry| &entry.id == id)
    }

    pub async fn hardware(&self) -> HardwareProfile {
        let probe = self.inner.services.hardware.clone();
        match tokio::task::spawn_blocking(move || probe.profile()).await {
            Ok(profile) => profile,
            Err(_) => self.inner.services.hardware.profile(),
        }
    }

    pub async fn overview(&self) -> ModelsOverview {
        let hardware = self.hardware().await;
        let recommendation = recommend_tier(&hardware);
        let installed = self.inner.services.store.installed().await;
        let mut models = Vec::new();
        for entry in self.catalog() {
            let state = self.state_of(&entry, installed.contains(&entry.id)).await;
            models.push(ModelStatus {
                fits: recommendation.fitting.contains(&entry.tier),
                recommended: is_recommended(&entry, recommendation.recommended),
                state,
                entry,
            });
        }
        ModelsOverview {
            hardware,
            recommendation,
            models,
        }
    }

    pub async fn installed_entries(&self) -> Vec<CatalogEntry> {
        let installed = self.inner.services.store.installed().await;
        self.catalog()
            .into_iter()
            .filter(|entry| installed.contains(&entry.id))
            .collect()
    }

    pub async fn location(&self, id: &ModelId) -> Option<ModelLocation> {
        self.inner.services.store.location(id).await
    }

    pub fn is_downloading(&self, id: &ModelId) -> bool {
        self.inner.active().contains_key(id)
    }

    pub fn download(&self, id: &ModelId) -> Result<DownloadTask, ModelError> {
        let entry = self.entry(id).ok_or(ModelError::UnknownModel)?;
        let cancel = Cancellation::new();
        {
            let mut active = self.inner.active();
            if active.contains_key(id) {
                return Err(ModelError::AlreadyDownloading);
            }
            active.insert(
                id.clone(),
                ActiveDownload {
                    cancel: cancel.clone(),
                    progress: ModelProgress {
                        downloaded_bytes: 0,
                        total_bytes: entry.size_bytes,
                    },
                },
            );
        }
        let inner = self.inner.clone();
        let id = id.clone();
        let handle = tokio::spawn(async move { inner.run_download(id, cancel).await });
        Ok(DownloadTask { handle })
    }

    pub fn cancel(&self, id: &ModelId) -> bool {
        let cancel = self
            .inner
            .active()
            .get(id)
            .map(|download| download.cancel.clone());
        cancel.map(|cancel| cancel.cancel()).is_some()
    }

    pub async fn remove(&self, id: &ModelId) -> Result<(), ModelError> {
        if self.entry(id).is_none() {
            return Err(ModelError::UnknownModel);
        }
        if self.is_downloading(id) {
            return Err(ModelError::Busy);
        }
        Ok(self.inner.services.store.remove(id).await?)
    }

    async fn state_of(&self, entry: &CatalogEntry, installed: bool) -> ModelState {
        if installed {
            return ModelState::Installed;
        }
        let running = self
            .inner
            .active()
            .get(&entry.id)
            .map(|download| download.progress);
        if let Some(progress) = running {
            return ModelState::Downloading {
                downloaded_bytes: progress.downloaded_bytes,
                total_bytes: progress.total_bytes,
            };
        }
        match self.inner.services.store.downloaded_bytes(&entry.id).await {
            0 => ModelState::Available,
            downloaded_bytes => ModelState::Partial { downloaded_bytes },
        }
    }
}

impl ManagerInner {
    fn active(&self) -> MutexGuard<'_, HashMap<ModelId, ActiveDownload>> {
        self.active.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn run_download(&self, id: ModelId, cancel: Cancellation) -> DownloadOutcome {
        let mut last_emit: Option<Instant> = None;
        let mut report = |progress: ModelProgress| {
            if let Some(download) = self.active().get_mut(&id) {
                download.progress = progress;
            }
            let finished = progress.downloaded_bytes >= progress.total_bytes;
            let due = last_emit.is_none_or(|at| at.elapsed() >= PROGRESS_EVENT_INTERVAL);
            if due || finished {
                last_emit = Some(Instant::now());
                self.services
                    .events
                    .emit(DomainEvent::ModelDownloadProgress {
                        model: id.clone(),
                        downloaded_bytes: progress.downloaded_bytes,
                        total_bytes: progress.total_bytes,
                    });
            }
        };
        let result = self
            .services
            .store
            .download(&id, &cancel, &mut report)
            .await;
        self.active().remove(&id);
        let (outcome, event) = match result {
            Ok(()) => (
                DownloadOutcome::Installed,
                DomainEvent::ModelInstalled { model: id },
            ),
            Err(ModelStoreError::Cancelled) => (
                DownloadOutcome::Cancelled,
                DomainEvent::ModelDownloadCancelled { model: id },
            ),
            Err(ModelStoreError::Failed(reason)) => (
                DownloadOutcome::Failed(reason),
                DomainEvent::ModelDownloadFailed { model: id, reason },
            ),
        };
        self.services.events.emit(event);
        outcome
    }
}

fn is_recommended(entry: &CatalogEntry, recommended: Option<Tier>) -> bool {
    entry.role == ModelRole::Primary && recommended == Some(entry.tier)
}
