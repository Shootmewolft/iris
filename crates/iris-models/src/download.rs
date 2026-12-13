use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use iris_domain::privacy::check_endpoint_host;
use reqwest::header::{CONTENT_RANGE, RANGE};
use reqwest::{Client, Response, StatusCode, Url, redirect};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio::fs::{self, File, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufWriter};
use tokio_util::sync::CancellationToken;

use crate::catalog::{Catalog, CatalogModel, ModelFile, ModelId};

const HUGGING_FACE_ORIGIN: &str = "https://huggingface.co";
const TRUSTED_HOSTS: [&str; 2] = ["huggingface.co", "hf.co"];
const HTTPS_SCHEME: &str = "https";
const DOMAIN_SEPARATOR: char = '.';
const ORIGIN_TRAILING_SEPARATOR: char = '/';
const USER_AGENT: &str = "Iris";
const PART_SUFFIX: &str = ".part";
const RANGE_UNIT: &str = "bytes";
const RANGE_START_SEPARATOR: char = '-';
const RANGE_UNIT_SEPARATOR: char = ' ';
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const READ_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_REDIRECTS: usize = 10;
const READ_BUFFER_BYTES: usize = 64 * 1024;
const WRITE_BUFFER_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum DownloadError {
    #[error("download origin is not allowed")]
    OriginNotAllowed,
    #[error("file not found on the server")]
    NotFound,
    #[error("network error")]
    Network,
    #[error("server answered with status {status}")]
    Http { status: u16 },
    #[error("server answered with an unexpected byte range")]
    UnexpectedResponse,
    #[error("downloaded file does not match its sha256")]
    HashMismatch,
    #[error("download cancelled")]
    Cancelled,
    #[error("disk is full")]
    DiskFull,
    #[error("file system error")]
    Io,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledModel {
    pub id: ModelId,
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OriginScope {
    HuggingFace,
    Loopback,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadOrigin {
    base: String,
    scope: OriginScope,
}

impl DownloadOrigin {
    pub fn hugging_face() -> Self {
        Self {
            base: HUGGING_FACE_ORIGIN.to_owned(),
            scope: OriginScope::HuggingFace,
        }
    }

    pub fn loopback(raw: &str) -> Result<Self, DownloadError> {
        let url = Url::parse(raw.trim()).map_err(|_| DownloadError::OriginNotAllowed)?;
        let host = url.host_str().ok_or(DownloadError::OriginNotAllowed)?;
        check_endpoint_host(host, false).map_err(|_| DownloadError::OriginNotAllowed)?;
        Ok(Self {
            base: raw
                .trim()
                .trim_end_matches(ORIGIN_TRAILING_SEPARATOR)
                .to_owned(),
            scope: OriginScope::Loopback,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.base
    }
}

pub struct Downloader {
    client: Client,
    origin: DownloadOrigin,
}

impl Downloader {
    pub fn new(origin: DownloadOrigin) -> Result<Self, DownloadError> {
        let scope = origin.scope;
        let policy = redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() >= MAX_REDIRECTS {
                attempt.stop()
            } else if redirect_allowed(attempt.url(), scope) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        let builder = Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .redirect(policy);
        let builder = match scope {
            OriginScope::HuggingFace => builder.https_only(true),
            OriginScope::Loopback => builder.no_proxy(),
        };
        let client = builder.build().map_err(|_| DownloadError::Network)?;
        Ok(Self { client, origin })
    }

    pub async fn download<F>(
        &self,
        model: &CatalogModel,
        file: &ModelFile,
        models_dir: &Path,
        cancel: &CancellationToken,
        mut on_progress: F,
    ) -> Result<PathBuf, DownloadError>
    where
        F: FnMut(DownloadProgress),
    {
        if cancel.is_cancelled() {
            return Err(DownloadError::Cancelled);
        }
        let dir = model_dir(models_dir, model);
        fs::create_dir_all(&dir).await.map_err(|e| io_error(&e))?;
        let final_path = dir.join(file.name());
        if has_size(&final_path, file.size_bytes()).await {
            return Ok(final_path);
        }
        let part_path = dir.join(format!("{}{PART_SUFFIX}", file.name()));
        let mut resume_from = file_len(&part_path).await.unwrap_or(0);
        if resume_from > file.size_bytes() {
            remove_if_present(&part_path).await?;
            resume_from = 0;
        }
        let mut hasher = Sha256::new();
        if resume_from > 0 {
            hash_file(&part_path, &mut hasher).await?;
        }
        if resume_from < file.size_bytes() {
            let transfer = Transfer {
                part_path: &part_path,
                total: file.size_bytes(),
                resume_from,
            };
            self.fetch(model, file, transfer, &mut hasher, cancel, &mut on_progress)
                .await?;
        }
        if hex_digest(hasher) != file.sha256() {
            remove_if_present(&part_path).await?;
            return Err(DownloadError::HashMismatch);
        }
        fs::rename(&part_path, &final_path)
            .await
            .map_err(|e| io_error(&e))?;
        Ok(final_path)
    }

    async fn fetch<F>(
        &self,
        model: &CatalogModel,
        file: &ModelFile,
        transfer: Transfer<'_>,
        hasher: &mut Sha256,
        cancel: &CancellationToken,
        on_progress: &mut F,
    ) -> Result<(), DownloadError>
    where
        F: FnMut(DownloadProgress),
    {
        let mut request = self.client.get(model.file_url(&self.origin, file));
        if transfer.resume_from > 0 {
            request = request.header(
                RANGE,
                format!(
                    "{RANGE_UNIT}={}{RANGE_START_SEPARATOR}",
                    transfer.resume_from
                ),
            );
        }
        let response = tokio::select! {
            biased;
            () = cancel.cancelled() => return Err(DownloadError::Cancelled),
            sent = request.send() => sent.map_err(|_| DownloadError::Network)?,
        };
        let written = match response.status() {
            StatusCode::PARTIAL_CONTENT
                if content_range_start(&response) == Some(transfer.resume_from) =>
            {
                transfer.resume_from
            }
            StatusCode::PARTIAL_CONTENT => return Err(DownloadError::UnexpectedResponse),
            StatusCode::OK => {
                *hasher = Sha256::new();
                0
            }
            StatusCode::NOT_FOUND => return Err(DownloadError::NotFound),
            other => {
                return Err(DownloadError::Http {
                    status: other.as_u16(),
                });
            }
        };
        let handle = open_part(transfer.part_path, written > 0).await?;
        let mut writer = BufWriter::with_capacity(WRITE_BUFFER_BYTES, handle);
        let streamed = stream_body(
            response,
            &mut writer,
            written,
            transfer.total,
            hasher,
            cancel,
            on_progress,
        )
        .await;
        writer.flush().await.map_err(|e| io_error(&e))?;
        writer
            .into_inner()
            .sync_all()
            .await
            .map_err(|e| io_error(&e))?;
        match streamed {
            Err(DownloadError::HashMismatch) => {
                remove_if_present(transfer.part_path).await?;
                Err(DownloadError::HashMismatch)
            }
            Err(error) => Err(error),
            Ok(done) if done < transfer.total => Err(DownloadError::Network),
            Ok(_) => Ok(()),
        }
    }
}

#[derive(Clone, Copy)]
struct Transfer<'a> {
    part_path: &'a Path,
    total: u64,
    resume_from: u64,
}

async fn stream_body<F>(
    mut response: Response,
    writer: &mut BufWriter<File>,
    mut written: u64,
    total: u64,
    hasher: &mut Sha256,
    cancel: &CancellationToken,
    on_progress: &mut F,
) -> Result<u64, DownloadError>
where
    F: FnMut(DownloadProgress),
{
    loop {
        let chunk = tokio::select! {
            biased;
            () = cancel.cancelled() => return Err(DownloadError::Cancelled),
            next = response.chunk() => next.map_err(|_| DownloadError::Network)?,
        };
        let Some(chunk) = chunk else {
            return Ok(written);
        };
        written += chunk.len() as u64;
        if written > total {
            return Err(DownloadError::HashMismatch);
        }
        hasher.update(&chunk);
        writer.write_all(&chunk).await.map_err(|e| io_error(&e))?;
        on_progress(DownloadProgress {
            downloaded_bytes: written,
            total_bytes: total,
        });
    }
}

pub fn model_dir(models_dir: &Path, model: &CatalogModel) -> PathBuf {
    models_dir.join(model.id().as_str())
}

pub async fn installed(models_dir: &Path, catalog: &Catalog) -> Vec<InstalledModel> {
    let mut found = Vec::new();
    for model in catalog.models() {
        if is_complete(models_dir, model).await {
            found.push(InstalledModel {
                id: model.id().clone(),
                dir: model_dir(models_dir, model),
            });
        }
    }
    found
}

pub async fn verify_installed(
    models_dir: &Path,
    model: &CatalogModel,
) -> Result<bool, DownloadError> {
    let dir = model_dir(models_dir, model);
    for file in model.files() {
        let path = dir.join(file.name());
        if !has_size(&path, file.size_bytes()).await {
            return Ok(false);
        }
        let mut hasher = Sha256::new();
        hash_file(&path, &mut hasher).await?;
        if hex_digest(hasher) != file.sha256() {
            return Ok(false);
        }
    }
    Ok(true)
}

async fn is_complete(models_dir: &Path, model: &CatalogModel) -> bool {
    let dir = model_dir(models_dir, model);
    for file in model.files() {
        if !has_size(&dir.join(file.name()), file.size_bytes()).await {
            return false;
        }
    }
    true
}

fn redirect_allowed(url: &Url, scope: OriginScope) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    match scope {
        OriginScope::HuggingFace => url.scheme() == HTTPS_SCHEME && is_trusted_host(host),
        OriginScope::Loopback => check_endpoint_host(host, false).is_ok(),
    }
}

fn is_trusted_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    TRUSTED_HOSTS.iter().any(|trusted| {
        host == *trusted
            || host
                .strip_suffix(trusted)
                .is_some_and(|prefix| prefix.ends_with(DOMAIN_SEPARATOR))
    })
}

fn content_range_start(response: &Response) -> Option<u64> {
    let value = response.headers().get(CONTENT_RANGE)?.to_str().ok()?;
    let (unit, range) = value.trim().split_once(RANGE_UNIT_SEPARATOR)?;
    if unit != RANGE_UNIT {
        return None;
    }
    let (start, _) = range.split_once(RANGE_START_SEPARATOR)?;
    start.trim().parse().ok()
}

async fn open_part(path: &Path, append: bool) -> Result<File, DownloadError> {
    let mut options = OpenOptions::new();
    options.create(true);
    if append {
        options.append(true);
    } else {
        options.write(true).truncate(true);
    }
    options.open(path).await.map_err(|e| io_error(&e))
}

async fn hash_file(path: &Path, hasher: &mut Sha256) -> Result<(), DownloadError> {
    let mut handle = File::open(path).await.map_err(|e| io_error(&e))?;
    let mut buffer = vec![0; READ_BUFFER_BYTES];
    loop {
        let read = handle.read(&mut buffer).await.map_err(|e| io_error(&e))?;
        if read == 0 {
            return Ok(());
        }
        hasher.update(&buffer[..read]);
    }
}

pub(crate) fn hex_digest(hasher: Sha256) -> String {
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

async fn file_len(path: &Path) -> Option<u64> {
    fs::metadata(path).await.ok().map(|meta| meta.len())
}

pub(crate) async fn has_size(path: &Path, expected: u64) -> bool {
    file_len(path).await == Some(expected)
}

pub(crate) async fn remove_if_present(path: &Path) -> Result<(), DownloadError> {
    match fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error(&error)),
    }
}

pub(crate) fn io_error(error: &std::io::Error) -> DownloadError {
    match error.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => DownloadError::DiskFull,
        _ => DownloadError::Io,
    }
}
