#![allow(clippy::unwrap_used, clippy::expect_used)]

use iris_models::download::{DownloadError, DownloadProgress};
use iris_models::ocr_pack::{OcrPack, OcrPackFile};
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const DETECTION: &str = "text-detection.onnx";
const RECOGNITION: &str = "text-recognition.onnx";

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn pack_file(name: &str, body: &[u8]) -> OcrPackFile {
    OcrPackFile::new(name, body.len() as u64, &sha_hex(body))
}

async fn serve(server: &MockServer, name: &str, body: &[u8]) {
    Mock::given(method("GET"))
        .and(path(format!("/{name}")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(body.to_vec()))
        .mount(server)
        .await;
}

#[tokio::test]
async fn installs_both_models_with_progress_and_reports_installed() {
    let server = MockServer::start().await;
    let detection = vec![7u8; 1500];
    let recognition = vec![9u8; 2500];
    serve(&server, DETECTION, &detection).await;
    serve(&server, RECOGNITION, &recognition).await;
    let pack = OcrPack::loopback(
        &server.uri(),
        vec![
            pack_file(DETECTION, &detection),
            pack_file(RECOGNITION, &recognition),
        ],
    )
    .unwrap();
    let models = tempfile::tempdir().unwrap();
    assert!(!pack.is_installed(models.path()));

    let mut last = None;
    let dir = pack
        .install(models.path(), &CancellationToken::new(), |progress| {
            last = Some(progress);
        })
        .await
        .unwrap();

    assert_eq!(dir, OcrPack::dir(models.path()));
    assert_eq!(std::fs::read(dir.join(DETECTION)).unwrap(), detection);
    assert_eq!(std::fs::read(dir.join(RECOGNITION)).unwrap(), recognition);
    assert_eq!(
        last,
        Some(DownloadProgress {
            downloaded_bytes: 4000,
            total_bytes: 4000
        })
    );
    assert!(pack.is_installed(models.path()));
}

#[tokio::test]
async fn a_corrupted_model_is_rejected_and_not_kept() {
    let server = MockServer::start().await;
    serve(&server, DETECTION, b"tampered").await;
    let pack = OcrPack::loopback(&server.uri(), vec![pack_file(DETECTION, b"original")]).unwrap();
    let models = tempfile::tempdir().unwrap();

    let result = pack
        .install(models.path(), &CancellationToken::new(), |_| {})
        .await;

    assert_eq!(result, Err(DownloadError::HashMismatch));
    assert!(!OcrPack::dir(models.path()).join(DETECTION).exists());
}

#[test]
fn only_loopback_test_origins_are_accepted() {
    assert_eq!(
        OcrPack::loopback("https://example.com", Vec::new()).err(),
        Some(DownloadError::OriginNotAllowed)
    );
}

#[test]
fn the_official_pack_pins_both_ocrs_models() {
    let pack = OcrPack::official().unwrap();
    let names: Vec<_> = pack.files().iter().map(OcrPackFile::name).collect();
    assert_eq!(names, [DETECTION, RECOGNITION]);
    assert_eq!(pack.total_bytes(), 2_499_479 + 9_713_177);
}
