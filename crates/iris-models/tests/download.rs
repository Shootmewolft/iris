#![allow(clippy::unwrap_used)]

use std::path::Path;

use iris_models::catalog::{Catalog, CatalogModel};
use iris_models::download::{
    DownloadError, DownloadOrigin, DownloadProgress, Downloader, installed, verify_installed,
};
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const MODEL_ID: &str = "test-model";
const FILE_NAME: &str = "weights.gguf";
const REPO: &str = "owner/repo";
const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";
const PART_SUFFIX: &str = ".part";
const RANGE: &str = "range";
const CONTENT_RANGE: &str = "content-range";
const USER_AGENT: &str = "user-agent";
const STATUS_OK: u16 = 200;
const STATUS_PARTIAL: u16 = 206;
const STATUS_NOT_FOUND: u16 = 404;
const LARGE_BODY_LEN: usize = 4 * 1024 * 1024;

fn payload(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn catalog_for(body: &[u8], sha: &str) -> Catalog {
    let raw = format!(
        r#"
[[models]]
id = "{MODEL_ID}"
display_name = "Test"
tier = "Medium"
role = "primary"
engine = "gguf"
license = "Apache-2.0"
repo = "{REPO}"
revision = "{REVISION}"
languages = {{ coverage = "multilingual" }}

[[models.files]]
name = "{FILE_NAME}"
size_bytes = {}
sha256 = "{sha}"
"#,
        body.len()
    );
    Catalog::parse(&raw).unwrap()
}

fn file_path() -> String {
    format!("/{REPO}/resolve/{REVISION}/{FILE_NAME}")
}

fn final_path(dir: &Path) -> std::path::PathBuf {
    dir.join(MODEL_ID).join(FILE_NAME)
}

fn part_path(dir: &Path) -> std::path::PathBuf {
    dir.join(MODEL_ID).join(format!("{FILE_NAME}{PART_SUFFIX}"))
}

fn model(catalog: &Catalog) -> &CatalogModel {
    &catalog.models()[0]
}

async fn downloader(server: &MockServer) -> Downloader {
    Downloader::new(DownloadOrigin::loopback(&server.uri()).unwrap()).unwrap()
}

#[tokio::test]
async fn downloads_full_file_verifies_hash_and_reports_progress() {
    let server = MockServer::start().await;
    let body = payload(1024);
    Mock::given(method("GET"))
        .and(path(file_path()))
        .respond_with(ResponseTemplate::new(STATUS_OK).set_body_bytes(body.clone()))
        .expect(1)
        .mount(&server)
        .await;
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    let model = model(&catalog);
    let mut last = None;
    let result = downloader(&server)
        .await
        .download(
            model,
            &model.files()[0],
            dir.path(),
            &CancellationToken::new(),
            |p| last = Some(p),
        )
        .await
        .unwrap();
    assert_eq!(result, final_path(dir.path()));
    assert_eq!(std::fs::read(final_path(dir.path())).unwrap(), body);
    assert!(!part_path(dir.path()).exists());
    assert_eq!(
        last,
        Some(DownloadProgress {
            downloaded_bytes: body.len() as u64,
            total_bytes: body.len() as u64
        })
    );
    let requests = server.received_requests().await.unwrap();
    assert!(requests[0].headers.get(RANGE).is_none());
    assert_eq!(requests[0].headers.get(USER_AGENT).unwrap(), "Iris");
}

#[tokio::test]
async fn resumes_partial_file_with_range_header() {
    let server = MockServer::start().await;
    let body = payload(1000);
    let offset = 400;
    Mock::given(method("GET"))
        .and(path(file_path()))
        .and(header(RANGE, format!("bytes={offset}-").as_str()))
        .respond_with(
            ResponseTemplate::new(STATUS_PARTIAL)
                .insert_header(
                    CONTENT_RANGE,
                    format!("bytes {offset}-{}/{}", body.len() - 1, body.len()).as_str(),
                )
                .set_body_bytes(body[offset..].to_vec()),
        )
        .expect(1)
        .mount(&server)
        .await;
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(MODEL_ID)).unwrap();
    std::fs::write(part_path(dir.path()), &body[..offset]).unwrap();
    let model = model(&catalog);
    downloader(&server)
        .await
        .download(
            model,
            &model.files()[0],
            dir.path(),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(std::fs::read(final_path(dir.path())).unwrap(), body);
    assert!(!part_path(dir.path()).exists());
    let requests: Vec<Request> = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].headers.get(RANGE).unwrap(),
        format!("bytes={offset}-").as_str()
    );
}

#[tokio::test]
async fn restarts_cleanly_when_server_ignores_range() {
    let server = MockServer::start().await;
    let body = payload(1000);
    Mock::given(method("GET"))
        .and(path(file_path()))
        .respond_with(ResponseTemplate::new(STATUS_OK).set_body_bytes(body.clone()))
        .expect(1)
        .mount(&server)
        .await;
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(MODEL_ID)).unwrap();
    std::fs::write(part_path(dir.path()), vec![0xFF; 300]).unwrap();
    let model = model(&catalog);
    downloader(&server)
        .await
        .download(
            model,
            &model.files()[0],
            dir.path(),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(std::fs::read(final_path(dir.path())).unwrap(), body);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].headers.get(RANGE).unwrap(), "bytes=300-");
}

#[tokio::test]
async fn hash_mismatch_deletes_part_and_errors() {
    let server = MockServer::start().await;
    let body = payload(512);
    Mock::given(method("GET"))
        .and(path(file_path()))
        .respond_with(ResponseTemplate::new(STATUS_OK).set_body_bytes(body.clone()))
        .mount(&server)
        .await;
    let catalog = catalog_for(&body, &sha_hex(b"something else"));
    let dir = tempfile::tempdir().unwrap();
    let model = model(&catalog);
    let error = downloader(&server)
        .await
        .download(
            model,
            &model.files()[0],
            dir.path(),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap_err();
    assert_eq!(error, DownloadError::HashMismatch);
    assert!(!part_path(dir.path()).exists());
    assert!(!final_path(dir.path()).exists());
}

#[tokio::test]
async fn missing_file_maps_to_not_found() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(STATUS_NOT_FOUND))
        .mount(&server)
        .await;
    let body = payload(16);
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    let model = model(&catalog);
    let error = downloader(&server)
        .await
        .download(
            model,
            &model.files()[0],
            dir.path(),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap_err();
    assert_eq!(error, DownloadError::NotFound);
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn full_disk_while_writing_maps_to_disk_full() {
    const FULL_DEVICE: &str = "/dev/full";
    let server = MockServer::start().await;
    let body = payload(LARGE_BODY_LEN);
    Mock::given(method("GET"))
        .and(path(file_path()))
        .respond_with(ResponseTemplate::new(STATUS_OK).set_body_bytes(body.clone()))
        .mount(&server)
        .await;
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    let model = model(&catalog);
    std::fs::create_dir_all(dir.path().join(MODEL_ID)).unwrap();
    std::os::unix::fs::symlink(FULL_DEVICE, part_path(dir.path())).unwrap();
    let error = downloader(&server)
        .await
        .download(
            model,
            &model.files()[0],
            dir.path(),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap_err();
    assert_eq!(error, DownloadError::DiskFull);
    assert!(!final_path(dir.path()).exists());
}

#[tokio::test]
async fn cancellation_keeps_part_for_later_resume() {
    let server = MockServer::start().await;
    let body = payload(LARGE_BODY_LEN);
    Mock::given(method("GET"))
        .and(path(file_path()))
        .respond_with(ResponseTemplate::new(STATUS_OK).set_body_bytes(body.clone()))
        .mount(&server)
        .await;
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    let model = model(&catalog);
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    let error = downloader(&server)
        .await
        .download(model, &model.files()[0], dir.path(), &cancel, |_| {
            trigger.cancel()
        })
        .await
        .unwrap_err();
    assert_eq!(error, DownloadError::Cancelled);
    assert!(!final_path(dir.path()).exists());
    let kept = std::fs::read(part_path(dir.path())).unwrap();
    assert!(!kept.is_empty());
    assert_eq!(kept, body[..kept.len()]);
}

#[tokio::test]
async fn cancelled_before_start_sends_no_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(STATUS_OK))
        .expect(0)
        .mount(&server)
        .await;
    let body = payload(16);
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    let model = model(&catalog);
    let cancel = CancellationToken::new();
    cancel.cancel();
    let error = downloader(&server)
        .await
        .download(model, &model.files()[0], dir.path(), &cancel, |_| {})
        .await
        .unwrap_err();
    assert_eq!(error, DownloadError::Cancelled);
}

#[test]
fn loopback_origin_rejects_public_hosts() {
    assert_eq!(
        DownloadOrigin::loopback("https://huggingface.co").unwrap_err(),
        DownloadError::OriginNotAllowed
    );
    assert_eq!(
        DownloadOrigin::loopback("http://192.168.1.10:8080").unwrap_err(),
        DownloadError::OriginNotAllowed
    );
}

#[tokio::test]
async fn installed_reports_only_complete_models() {
    let body = payload(64);
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    assert!(installed(dir.path(), &catalog).await.is_empty());
    std::fs::create_dir_all(dir.path().join(MODEL_ID)).unwrap();
    std::fs::write(final_path(dir.path()), &body[..10]).unwrap();
    assert!(installed(dir.path(), &catalog).await.is_empty());
    std::fs::write(final_path(dir.path()), &body).unwrap();
    let found = installed(dir.path(), &catalog).await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id.as_str(), MODEL_ID);
    assert_eq!(found[0].dir, dir.path().join(MODEL_ID));
}

#[tokio::test]
async fn verify_installed_detects_corrupted_files() {
    let body = payload(64);
    let catalog = catalog_for(&body, &sha_hex(&body));
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(MODEL_ID)).unwrap();
    std::fs::write(final_path(dir.path()), &body).unwrap();
    assert!(verify_installed(dir.path(), model(&catalog)).await.unwrap());
    let mut corrupted = body.clone();
    corrupted[0] ^= 0xFF;
    std::fs::write(final_path(dir.path()), &corrupted).unwrap();
    assert!(!verify_installed(dir.path(), model(&catalog)).await.unwrap());
}
