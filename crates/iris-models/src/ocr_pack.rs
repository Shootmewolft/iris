use std::path::{Path, PathBuf};

use iris_domain::privacy::check_endpoint_host;
use reqwest::{Client, StatusCode, Url, redirect};
use sha2::{Digest, Sha256};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

use crate::download::{
    DownloadError, DownloadProgress, has_size, hex_digest, io_error, remove_if_present,
};

const OFFICIAL_ORIGIN: &str = "https://ocrs-models.s3-accelerate.amazonaws.com";
const PACK_DIR: &str = "ocrs";
const PART_SUFFIX: &str = ".part";
const USER_AGENT: &str = "Iris";
const PATH_SEPARATOR: char = '/';
const DETECTION_FILE: &str = "text-detection.onnx";
const DETECTION_BYTES: u64 = 2_499_479;
const DETECTION_SHA256: &str = "a917b23dbd9524b465df7e922641b3ff2981623df4ded5a0234004ef2fee7cfe";
const RECOGNITION_FILE: &str = "text-recognition.onnx";
const RECOGNITION_BYTES: u64 = 9_713_177;
const RECOGNITION_SHA256: &str = "86c145c2edb96c8caed5b1ebb8f44d706408922211451c309c625157dd6061c5";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrPackFile {
    name: String,
    size_bytes: u64,
    sha256: String,
}

impl OcrPackFile {
    pub fn new(name: &str, size_bytes: u64, sha256: &str) -> Self {
        Self {
            name: name.to_owned(),
            size_bytes,
            sha256: sha256.to_owned(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }
}

pub struct OcrPack {
    client: Client,
    origin: String,
    files: Vec<OcrPackFile>,
}

impl OcrPack {
    pub fn official() -> Result<Self, DownloadError> {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .https_only(true)
            .redirect(redirect::Policy::none())
            .build()
            .map_err(|_| DownloadError::Network)?;
        Ok(Self {
            client,
            origin: OFFICIAL_ORIGIN.to_owned(),
            files: vec![
                OcrPackFile::new(DETECTION_FILE, DETECTION_BYTES, DETECTION_SHA256),
                OcrPackFile::new(RECOGNITION_FILE, RECOGNITION_BYTES, RECOGNITION_SHA256),
            ],
        })
    }

    pub fn loopback(origin: &str, files: Vec<OcrPackFile>) -> Result<Self, DownloadError> {
        let url = Url::parse(origin.trim()).map_err(|_| DownloadError::OriginNotAllowed)?;
        let host = url.host_str().ok_or(DownloadError::OriginNotAllowed)?;
        check_endpoint_host(host, false).map_err(|_| DownloadError::OriginNotAllowed)?;
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .no_proxy()
            .redirect(redirect::Policy::none())
            .build()
            .map_err(|_| DownloadError::Network)?;
        Ok(Self {
            client,
            origin: origin.trim().trim_end_matches(PATH_SEPARATOR).to_owned(),
            files,
        })
    }

    pub fn dir(models_dir: &Path) -> PathBuf {
        models_dir.join(PACK_DIR)
    }

    pub fn files(&self) -> &[OcrPackFile] {
        &self.files
    }

    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(OcrPackFile::size_bytes).sum()
    }

    pub fn is_installed(&self, models_dir: &Path) -> bool {
        let dir = Self::dir(models_dir);
        self.files.iter().all(|file| {
            std::fs::metadata(dir.join(&file.name)).is_ok_and(|meta| meta.len() == file.size_bytes)
        })
    }

    pub async fn install<F>(
        &self,
        models_dir: &Path,
        cancel: &CancellationToken,
        mut on_progress: F,
    ) -> Result<PathBuf, DownloadError>
    where
        F: FnMut(DownloadProgress),
    {
        let dir = Self::dir(models_dir);
        fs::create_dir_all(&dir).await.map_err(|e| io_error(&e))?;
        let total_bytes = self.total_bytes();
        let mut done = 0;
        for file in &self.files {
            let target = dir.join(&file.name);
            if !has_size(&target, file.size_bytes).await {
                self.fetch(file, &target, cancel, |bytes| {
                    on_progress(DownloadProgress {
                        downloaded_bytes: done + bytes,
                        total_bytes,
                    });
                })
                .await?;
            }
            done += file.size_bytes;
            on_progress(DownloadProgress {
                downloaded_bytes: done,
                total_bytes,
            });
        }
        Ok(dir)
    }

    async fn fetch<F>(
        &self,
        file: &OcrPackFile,
        target: &Path,
        cancel: &CancellationToken,
        mut on_bytes: F,
    ) -> Result<(), DownloadError>
    where
        F: FnMut(u64),
    {
        let part = target.with_file_name(format!("{}{PART_SUFFIX}", file.name));
        let url = format!("{}{PATH_SEPARATOR}{}", self.origin, file.name);
        let mut response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| DownloadError::Network)?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Err(DownloadError::NotFound),
            status => {
                return Err(DownloadError::Http {
                    status: status.as_u16(),
                });
            }
        }
        let mut output = fs::File::create(&part).await.map_err(|e| io_error(&e))?;
        let mut hasher = Sha256::new();
        let mut received = 0;
        loop {
            if cancel.is_cancelled() {
                remove_if_present(&part).await?;
                return Err(DownloadError::Cancelled);
            }
            let Some(chunk) = response.chunk().await.map_err(|_| DownloadError::Network)? else {
                break;
            };
            hasher.update(&chunk);
            output.write_all(&chunk).await.map_err(|e| io_error(&e))?;
            received += chunk.len() as u64;
            on_bytes(received);
        }
        output.flush().await.map_err(|e| io_error(&e))?;
        drop(output);
        if received != file.size_bytes || hex_digest(hasher) != file.sha256 {
            remove_if_present(&part).await?;
            return Err(DownloadError::HashMismatch);
        }
        fs::rename(&part, target).await.map_err(|e| io_error(&e))
    }
}
