use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use thiserror::Error;

use crate::engine::Tier;
use crate::language::LanguagePair;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ModelIdError {
    #[error("model id is blank")]
    Blank,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelId(String);

impl ModelId {
    pub fn new(raw: &str) -> Result<Self, ModelIdError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(ModelIdError::Blank)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelFormat {
    Gguf,
    OpusMt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelRole {
    Primary,
    Alternative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelLicense {
    Apache2,
    Mit,
    CcBy4,
}

impl ModelLicense {
    pub fn requires_attribution(self) -> bool {
        matches!(self, Self::CcBy4)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanguageCoverage {
    Multilingual,
    Pairs(Vec<LanguagePair>),
}

impl LanguageCoverage {
    pub fn supports(&self, pair: &LanguagePair) -> bool {
        match self {
            Self::Multilingual => true,
            Self::Pairs(pairs) => pairs.contains(pair),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: ModelId,
    pub display_name: String,
    pub tier: Tier,
    pub role: ModelRole,
    pub format: ModelFormat,
    pub license: ModelLicense,
    pub languages: LanguageCoverage,
    pub size_bytes: u64,
}

impl CatalogEntry {
    pub fn supports(&self, pair: &LanguagePair) -> bool {
        self.languages.supports(pair)
    }

    pub fn attribution_required(&self) -> bool {
        self.license.requires_attribution()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelLocation {
    pub dir: PathBuf,
    pub main_file: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DownloadFailure {
    #[error("model is not in the catalog")]
    UnknownModel,
    #[error("download origin is not allowed")]
    NotAllowed,
    #[error("file not found on the server")]
    NotFound,
    #[error("network error")]
    Network,
    #[error("downloaded data failed verification")]
    Integrity,
    #[error("disk is full")]
    DiskFull,
    #[error("file system error")]
    Storage,
}

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ModelStoreError {
    #[error(transparent)]
    Failed(#[from] DownloadFailure),
    #[error("download cancelled")]
    Cancelled,
}

type CancelListener = Box<dyn FnOnce() + Send>;

#[derive(Default)]
struct CancellationState {
    cancelled: AtomicBool,
    listeners: Mutex<Vec<CancelListener>>,
}

#[derive(Clone, Default)]
pub struct Cancellation {
    state: Arc<CancellationState>,
}

impl Cancellation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        if self.state.cancelled.swap(true, Ordering::SeqCst) {
            return;
        }
        let listeners = std::mem::take(&mut *self.listeners());
        listeners.into_iter().for_each(|listener| listener());
    }

    pub fn is_cancelled(&self) -> bool {
        self.state.cancelled.load(Ordering::SeqCst)
    }

    pub fn on_cancel(&self, listener: impl FnOnce() + Send + 'static) {
        let mut listeners = self.listeners();
        if self.is_cancelled() {
            drop(listeners);
            listener();
        } else {
            listeners.push(Box::new(listener));
        }
    }

    fn listeners(&self) -> MutexGuard<'_, Vec<CancelListener>> {
        self.state
            .listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupEngine {
    Catalog(ModelId),
    Configured,
}

pub fn basic_fallback(
    main: Option<&ModelId>,
    installed: &[CatalogEntry],
    pair: &LanguagePair,
) -> Option<ModelId> {
    installed
        .iter()
        .filter(|entry| entry.tier == Tier::Basic && entry.supports(pair))
        .find(|entry| Some(&entry.id) != main)
        .map(|entry| entry.id.clone())
}

pub fn choose_startup_engine(
    preferred: Option<&ModelId>,
    installed: &[CatalogEntry],
    pair: &LanguagePair,
    has_configured: bool,
) -> StartupEngine {
    let usable = |entry: &&CatalogEntry| entry.supports(pair);
    let preferred_entry = preferred
        .and_then(|id| installed.iter().find(|entry| &entry.id == id))
        .filter(usable);
    if let Some(entry) = preferred_entry {
        return StartupEngine::Catalog(entry.id.clone());
    }
    if has_configured {
        return StartupEngine::Configured;
    }
    installed
        .iter()
        .filter(|entry| entry.tier == Tier::Basic)
        .find(usable)
        .map_or(StartupEngine::Configured, |entry| {
            StartupEngine::Catalog(entry.id.clone())
        })
}
