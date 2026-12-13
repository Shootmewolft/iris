#![allow(clippy::unwrap_used)]

use iris_domain::engine::Tier;
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::models::{
    Cancellation, DownloadFailure, LanguageCoverage, ModelFormat, ModelId, ModelLicense,
    ModelProgress, ModelRole, ModelStoreError,
};
use iris_domain::ports::ModelStore;
use iris_models::catalog::Catalog;
use iris_models::download::{DownloadOrigin, Downloader};
use iris_models::store::CatalogStore;
use sha2::{Digest, Sha256};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODEL_ID: &str = "pair-model";
const WEIGHTS: &str = "model.safetensors";
const CONFIG: &str = "config.json";
const REPO: &str = "owner/repo";
const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";
const STATUS_OK: u16 = 200;
const WEIGHTS_LEN: usize = 2048;
const CONFIG_LEN: usize = 64;

fn payload(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| ((i % 251) as u8).wrapping_add(seed))
        .collect()
}

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn catalog(weights: &[u8], config: &[u8]) -> Catalog {
    let raw = format!(
        r#"
[[models]]
id = "{MODEL_ID}"
display_name = "Pair model"
tier = "Basic"
role = "primary"
engine = "opus_mt"
license = "CC-BY-4.0"
repo = "{REPO}"
revision = "{REVISION}"
languages = {{ coverage = "pairs", pairs = [{{ source = "en", target = "es" }}] }}

[[models.files]]
name = "{WEIGHTS}"
size_bytes = {}
sha256 = "{}"

[[models.files]]
name = "{CONFIG}"
size_bytes = {}
sha256 = "{}"
"#,
        weights.len(),
        sha_hex(weights),
        config.len(),
        sha_hex(config)
    );
    Catalog::parse(&raw).unwrap()
}

fn file_path(name: &str) -> String {
    format!("/{REPO}/resolve/{REVISION}/{name}")
}

async fn serve(server: &MockServer, name: &str, body: Vec<u8>) {
    Mock::given(method("GET"))
        .and(path(file_path(name)))
        .respond_with(ResponseTemplate::new(STATUS_OK).set_body_bytes(body))
        .mount(server)
        .await;
}

struct Fixture {
    _dir: tempfile::TempDir,
    models_dir: std::path::PathBuf,
    store: CatalogStore,
    server: MockServer,
    weights: Vec<u8>,
    config: Vec<u8>,
}

async fn fixture() -> Fixture {
    let server = MockServer::start().await;
    let weights = payload(WEIGHTS_LEN, 1);
    let config = payload(CONFIG_LEN, 7);
    let dir = tempfile::tempdir().unwrap();
    let models_dir = dir.path().join("models");
    let downloader = Downloader::new(DownloadOrigin::loopback(&server.uri()).unwrap()).unwrap();
    let store = CatalogStore::new(catalog(&weights, &config), downloader, models_dir.clone());
    Fixture {
        _dir: dir,
        models_dir,
        store,
        server,
        weights,
        config,
    }
}

fn id() -> ModelId {
    ModelId::new(MODEL_ID).unwrap()
}

#[tokio::test]
async fn catalog_entries_map_to_domain_shapes() {
    let fixture = fixture().await;
    let entries = fixture.store.catalog();
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry.id, id());
    assert_eq!(entry.tier, Tier::Basic);
    assert_eq!(entry.role, ModelRole::Primary);
    assert_eq!(entry.format, ModelFormat::OpusMt);
    assert_eq!(entry.license, ModelLicense::CcBy4);
    assert!(entry.attribution_required());
    assert_eq!(entry.size_bytes, (WEIGHTS_LEN + CONFIG_LEN) as u64);
    let en_es = LanguagePair::new(
        LanguageCode::parse("en").unwrap(),
        LanguageCode::parse("es").unwrap(),
    );
    assert_eq!(entry.languages, LanguageCoverage::Pairs(vec![en_es]));
}

#[tokio::test]
async fn download_reports_model_wide_progress_and_installs_every_file() {
    let fixture = fixture().await;
    serve(&fixture.server, WEIGHTS, fixture.weights.clone()).await;
    serve(&fixture.server, CONFIG, fixture.config.clone()).await;
    let mut seen: Vec<ModelProgress> = Vec::new();
    let mut record = |progress: ModelProgress| seen.push(progress);
    fixture
        .store
        .download(&id(), &Cancellation::new(), &mut record)
        .await
        .unwrap();
    let total = (WEIGHTS_LEN + CONFIG_LEN) as u64;
    assert!(seen.iter().all(|progress| progress.total_bytes == total));
    assert!(
        seen.windows(2)
            .all(|pair| pair[0].downloaded_bytes <= pair[1].downloaded_bytes)
    );
    assert_eq!(seen.last().unwrap().downloaded_bytes, total);
    assert_eq!(fixture.store.installed().await, vec![id()]);
    assert_eq!(fixture.store.downloaded_bytes(&id()).await, total);
    let location = fixture.store.location(&id()).await.unwrap();
    assert_eq!(location.dir, fixture.models_dir.join(MODEL_ID));
    assert_eq!(location.main_file, location.dir.join(WEIGHTS));
}

#[tokio::test]
async fn nothing_is_installed_before_download() {
    let fixture = fixture().await;
    assert!(fixture.store.installed().await.is_empty());
    assert_eq!(fixture.store.downloaded_bytes(&id()).await, 0);
    assert_eq!(fixture.store.location(&id()).await, None);
}

#[tokio::test]
async fn cancelled_download_reports_cancelled() {
    let fixture = fixture().await;
    let cancel = Cancellation::new();
    cancel.cancel();
    let result = fixture.store.download(&id(), &cancel, &mut |_| {}).await;
    assert_eq!(result, Err(ModelStoreError::Cancelled));
    assert!(fixture.store.installed().await.is_empty());
}

#[tokio::test]
async fn unknown_model_is_a_typed_failure() {
    let fixture = fixture().await;
    let unknown = ModelId::new("missing").unwrap();
    let result = fixture
        .store
        .download(&unknown, &Cancellation::new(), &mut |_| {})
        .await;
    assert_eq!(
        result,
        Err(ModelStoreError::Failed(DownloadFailure::UnknownModel))
    );
}

#[tokio::test]
async fn missing_remote_file_is_a_not_found_failure() {
    let fixture = fixture().await;
    let result = fixture
        .store
        .download(&id(), &Cancellation::new(), &mut |_| {})
        .await;
    assert_eq!(
        result,
        Err(ModelStoreError::Failed(DownloadFailure::NotFound))
    );
}

#[tokio::test]
async fn remove_deletes_the_installed_model() {
    let fixture = fixture().await;
    serve(&fixture.server, WEIGHTS, fixture.weights.clone()).await;
    serve(&fixture.server, CONFIG, fixture.config.clone()).await;
    fixture
        .store
        .download(&id(), &Cancellation::new(), &mut |_| {})
        .await
        .unwrap();
    fixture.store.remove(&id()).await.unwrap();
    assert!(fixture.store.installed().await.is_empty());
    assert!(!fixture.models_dir.join(MODEL_ID).exists());
    assert_eq!(fixture.store.remove(&id()).await, Ok(()));
}

#[tokio::test]
async fn partial_download_counts_toward_downloaded_bytes() {
    let fixture = fixture().await;
    let model_dir = fixture.models_dir.join(MODEL_ID);
    std::fs::create_dir_all(&model_dir).unwrap();
    std::fs::write(model_dir.join(CONFIG), &fixture.config).unwrap();
    std::fs::write(model_dir.join(format!("{WEIGHTS}.part")), [0_u8; 100]).unwrap();
    assert_eq!(
        fixture.store.downloaded_bytes(&id()).await,
        (CONFIG_LEN + 100) as u64
    );
}
