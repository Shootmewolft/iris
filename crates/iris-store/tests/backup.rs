#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Fixture, new_document};
use iris_domain::ports::DocumentRepo;
use iris_store::SqliteStore;
use iris_store::backup::{BackupError, apply_staged_restore, create_backup, stage_restore};

const CONFIG_TEXT: &str = "onboarding_done = true\n";

struct Layout {
    _dir: tempfile::TempDir,
    root: std::path::PathBuf,
}

impl Layout {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        Self { _dir: dir, root }
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.root.join(name)
    }
}

#[test]
fn backup_restores_library_and_config_on_next_start() {
    let fixture = Fixture::new();
    fixture
        .store
        .upsert_document(&new_document(b"doc", "/books/a.pdf", 10))
        .unwrap();
    let layout = Layout::new();
    let config = layout.path("config.toml");
    std::fs::write(&config, CONFIG_TEXT).unwrap();
    let archive = layout.path("iris-backup.zip");
    create_backup(&fixture.store, &config, &archive).unwrap();

    let target = Layout::new();
    let staging = target.path("restore");
    stage_restore(&archive, &staging).unwrap();
    let database = target.path("library.db");
    let restored_config = target.path("config.toml");
    assert!(apply_staged_restore(&staging, &database, &restored_config).unwrap());

    let reopened = SqliteStore::open(&database).unwrap();
    assert_eq!(reopened.documents().unwrap().len(), 1);
    assert_eq!(
        std::fs::read_to_string(&restored_config).unwrap(),
        CONFIG_TEXT
    );
    assert!(!staging.exists());
}

#[test]
fn backup_without_a_config_file_restores_only_the_library() {
    let fixture = Fixture::new();
    let layout = Layout::new();
    let archive = layout.path("iris-backup.zip");
    create_backup(&fixture.store, &layout.path("missing.toml"), &archive).unwrap();

    let target = Layout::new();
    let staging = target.path("restore");
    stage_restore(&archive, &staging).unwrap();
    let restored_config = target.path("config.toml");
    assert!(apply_staged_restore(&staging, &target.path("library.db"), &restored_config).unwrap());
    assert!(!restored_config.exists());
}

#[test]
fn nothing_staged_means_nothing_to_apply() {
    let target = Layout::new();
    assert!(
        !apply_staged_restore(
            &target.path("restore"),
            &target.path("library.db"),
            &target.path("config.toml")
        )
        .unwrap()
    );
}

#[test]
fn files_that_are_not_iris_backups_are_rejected() {
    let layout = Layout::new();
    let archive = layout.path("other.zip");
    std::fs::write(&archive, b"not a zip").unwrap();
    assert_eq!(
        stage_restore(&archive, &layout.path("restore")),
        Err(BackupError::NotABackup)
    );
    assert!(!layout.path("restore").exists());
}

#[test]
fn a_backup_from_a_newer_iris_is_refused_before_it_replaces_the_library() {
    let fixture = Fixture::new();
    fixture
        .store
        .upsert_document(&new_document(b"a", "/books/a.pdf", 1))
        .unwrap();
    let layout = Layout::new();
    let config = layout.path("config.toml");
    std::fs::write(&config, CONFIG_TEXT).unwrap();
    let archive = layout.path("backup.zip");
    create_backup(&fixture.store, &config, &archive).unwrap();
    let staging = layout.path("restore");
    stage_restore(&archive, &staging).unwrap();
    let staged = staging.join("library.db");
    rusqlite::Connection::open(&staged)
        .unwrap()
        .execute_batch("PRAGMA user_version = 99")
        .unwrap();
    let rearchived = layout.path("from-newer.zip");
    rezip(&archive, &staged, &rearchived);

    assert_eq!(
        stage_restore(&rearchived, &layout.path("again")),
        Err(BackupError::FromNewerVersion)
    );
    assert!(!layout.path("again").exists());
}

fn rezip(original: &std::path::Path, database: &std::path::Path, target: &std::path::Path) {
    let mut source = zip::ZipArchive::new(std::fs::File::open(original).unwrap()).unwrap();
    let mut writer = zip::ZipWriter::new(std::fs::File::create(target).unwrap());
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let name = entry.name().unwrap().into_owned();
        writer
            .start_file(&*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        if name == "library.db" {
            std::io::Write::write_all(&mut writer, &std::fs::read(database).unwrap()).unwrap();
        } else {
            std::io::copy(&mut entry, &mut writer).unwrap();
        }
    }
    writer.finish().unwrap();
}
