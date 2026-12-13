use std::io::ErrorKind;
use std::path::PathBuf;

use async_trait::async_trait;
use iris_domain::models::{
    Cancellation, CatalogEntry, DownloadFailure, LanguageCoverage as DomainCoverage, ModelFormat,
    ModelId as DomainModelId, ModelLicense, ModelLocation, ModelProgress, ModelRole as DomainRole,
    ModelStoreError,
};
use iris_domain::ports::{ModelStore, ProgressSink};
use tokio::fs;
use tokio_util::sync::CancellationToken;

use crate::catalog::{Catalog, CatalogModel, LanguageCoverage, License, ModelEngine, ModelRole};
use crate::download::{self, DownloadError, Downloader, model_dir};

const PART_SUFFIX: &str = ".part";

pub struct CatalogStore {
    catalog: Catalog,
    downloader: Downloader,
    models_dir: PathBuf,
}

impl CatalogStore {
    pub fn new(catalog: Catalog, downloader: Downloader, models_dir: PathBuf) -> Self {
        Self {
            catalog,
            downloader,
            models_dir,
        }
    }

    fn find(&self, id: &DomainModelId) -> Option<&CatalogModel> {
        self.catalog
            .models()
            .iter()
            .find(|model| model.id().as_str() == id.as_str())
    }

    async fn is_installed(&self, model: &CatalogModel) -> bool {
        let dir = model_dir(&self.models_dir, model);
        for file in model.files() {
            if file_len(&dir.join(file.name())).await != Some(file.size_bytes()) {
                return false;
            }
        }
        true
    }
}

#[async_trait]
impl ModelStore for CatalogStore {
    fn catalog(&self) -> Vec<CatalogEntry> {
        self.catalog
            .models()
            .iter()
            .filter_map(catalog_entry)
            .collect()
    }

    async fn installed(&self) -> Vec<DomainModelId> {
        download::installed(&self.models_dir, &self.catalog)
            .await
            .into_iter()
            .filter_map(|model| DomainModelId::new(model.id.as_str()).ok())
            .collect()
    }

    async fn downloaded_bytes(&self, id: &DomainModelId) -> u64 {
        let Some(model) = self.find(id) else {
            return 0;
        };
        let dir = model_dir(&self.models_dir, model);
        let mut total: u64 = 0;
        for file in model.files() {
            let complete = file_len(&dir.join(file.name())).await;
            let partial = file_len(&dir.join(format!("{}{PART_SUFFIX}", file.name()))).await;
            let bytes = match complete {
                Some(len) if len == file.size_bytes() => len,
                _ => partial.unwrap_or(0).min(file.size_bytes()),
            };
            total = total.saturating_add(bytes);
        }
        total
    }

    async fn download(
        &self,
        id: &DomainModelId,
        cancel: &Cancellation,
        progress: ProgressSink<'_>,
    ) -> Result<(), ModelStoreError> {
        let model = self.find(id).ok_or(DownloadFailure::UnknownModel)?;
        let token = CancellationToken::new();
        let trigger = token.clone();
        cancel.on_cancel(move || trigger.cancel());
        let total = model.total_size_bytes();
        let mut completed: u64 = 0;
        for file in model.files() {
            let base = completed;
            self.downloader
                .download(model, file, &self.models_dir, &token, |step| {
                    progress(ModelProgress {
                        downloaded_bytes: base.saturating_add(step.downloaded_bytes),
                        total_bytes: total,
                    });
                })
                .await
                .map_err(store_error)?;
            completed = completed.saturating_add(file.size_bytes());
            progress(ModelProgress {
                downloaded_bytes: completed,
                total_bytes: total,
            });
        }
        Ok(())
    }

    async fn remove(&self, id: &DomainModelId) -> Result<(), DownloadFailure> {
        let model = self.find(id).ok_or(DownloadFailure::UnknownModel)?;
        match fs::remove_dir_all(model_dir(&self.models_dir, model)).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(DownloadFailure::Storage),
        }
    }

    async fn location(&self, id: &DomainModelId) -> Option<ModelLocation> {
        let model = self.find(id)?;
        if !self.is_installed(model).await {
            return None;
        }
        let dir = model_dir(&self.models_dir, model);
        let main_file = dir.join(model.files().first()?.name());
        Some(ModelLocation { dir, main_file })
    }
}

fn catalog_entry(model: &CatalogModel) -> Option<CatalogEntry> {
    Some(CatalogEntry {
        id: DomainModelId::new(model.id().as_str()).ok()?,
        display_name: model.display_name().to_owned(),
        tier: model.tier(),
        role: match model.role() {
            ModelRole::Primary => DomainRole::Primary,
            ModelRole::Alternative => DomainRole::Alternative,
        },
        format: match model.engine() {
            ModelEngine::Gguf => ModelFormat::Gguf,
            ModelEngine::OpusMt => ModelFormat::OpusMt,
        },
        license: match model.license() {
            License::Apache2 => ModelLicense::Apache2,
            License::Mit => ModelLicense::Mit,
            License::CcBy4 => ModelLicense::CcBy4,
        },
        languages: match model.languages() {
            LanguageCoverage::Multilingual => DomainCoverage::Multilingual,
            LanguageCoverage::Pairs { pairs } => DomainCoverage::Pairs(pairs.clone()),
        },
        size_bytes: model.total_size_bytes(),
    })
}

fn store_error(error: DownloadError) -> ModelStoreError {
    let failure = match error {
        DownloadError::Cancelled => return ModelStoreError::Cancelled,
        DownloadError::OriginNotAllowed => DownloadFailure::NotAllowed,
        DownloadError::NotFound => DownloadFailure::NotFound,
        DownloadError::Network | DownloadError::Http { .. } => DownloadFailure::Network,
        DownloadError::UnexpectedResponse | DownloadError::HashMismatch => {
            DownloadFailure::Integrity
        }
        DownloadError::DiskFull => DownloadFailure::DiskFull,
        DownloadError::Io => DownloadFailure::Storage,
    };
    ModelStoreError::Failed(failure)
}

async fn file_len(path: &std::path::Path) -> Option<u64> {
    fs::metadata(path).await.ok().map(|meta| meta.len())
}
