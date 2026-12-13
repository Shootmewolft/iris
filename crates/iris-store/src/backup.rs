use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};
use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::SqliteStore;

const MANIFEST_ENTRY: &str = "iris-backup.txt";
const MANIFEST_CONTENT: &str = "iris-backup 1";
const DATABASE_ENTRY: &str = "library.db";
const CONFIG_ENTRY: &str = "config.toml";
const SNAPSHOT_SUFFIX: &str = "snapshot";
const SQLITE_SIDECAR_SUFFIXES: [&str; 2] = ["-wal", "-shm"];
const INTEGRITY_OK: &str = "ok";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BackupError {
    #[error("the file is not an Iris backup")]
    NotABackup,
    #[error("the backup was made by a newer version of Iris")]
    FromNewerVersion,
    #[error("the backup could not be read or written")]
    Io,
    #[error("the library could not be copied")]
    Store,
}

impl From<std::io::Error> for BackupError {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}

impl From<zip::result::ZipError> for BackupError {
    fn from(_: zip::result::ZipError) -> Self {
        Self::NotABackup
    }
}

pub fn create_backup(
    store: &SqliteStore,
    config: &Path,
    archive: &Path,
) -> Result<(), BackupError> {
    let snapshot = archive.with_extension(SNAPSHOT_SUFFIX);
    let _ = fs::remove_file(&snapshot);
    store
        .snapshot_to(&snapshot)
        .map_err(|_| BackupError::Store)?;
    let written = write_archive(&snapshot, config, archive);
    let _ = fs::remove_file(&snapshot);
    written
}

fn write_archive(snapshot: &Path, config: &Path, archive: &Path) -> Result<(), BackupError> {
    let mut writer = ZipWriter::new(File::create(archive)?);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options)?;
    writer.write_all(MANIFEST_CONTENT.as_bytes())?;
    writer.start_file(DATABASE_ENTRY, options)?;
    writer.write_all(&fs::read(snapshot)?)?;
    if let Ok(text) = fs::read(config) {
        writer.start_file(CONFIG_ENTRY, options)?;
        writer.write_all(&text)?;
    }
    writer.finish()?;
    Ok(())
}

pub fn stage_restore(archive: &Path, staging: &Path) -> Result<(), BackupError> {
    let staged = extract(archive, staging);
    if staged.is_err() {
        let _ = fs::remove_dir_all(staging);
    }
    staged
}

fn extract(archive: &Path, staging: &Path) -> Result<(), BackupError> {
    let mut zip = ZipArchive::new(File::open(archive)?)?;
    if read_entry(&mut zip, MANIFEST_ENTRY)?.as_deref() != Some(MANIFEST_CONTENT.as_bytes()) {
        return Err(BackupError::NotABackup);
    }
    let database = read_entry(&mut zip, DATABASE_ENTRY)?.ok_or(BackupError::NotABackup)?;
    let config = read_entry(&mut zip, CONFIG_ENTRY)?;
    let _ = fs::remove_dir_all(staging);
    fs::create_dir_all(staging)?;
    let staged_database = staging.join(DATABASE_ENTRY);
    fs::write(&staged_database, database)?;
    if !is_intact(&staged_database) {
        return Err(BackupError::NotABackup);
    }
    if is_from_newer_version(&staged_database) {
        return Err(BackupError::FromNewerVersion);
    }
    if let Some(config) = config {
        fs::write(staging.join(CONFIG_ENTRY), config)?;
    }
    Ok(())
}

fn read_entry(zip: &mut ZipArchive<File>, name: &str) -> Result<Option<Vec<u8>>, BackupError> {
    let mut entry = match zip.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(_) => return Err(BackupError::NotABackup),
    };
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}

fn is_from_newer_version(database: &Path) -> bool {
    Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .is_ok_and(|connection| crate::schema::is_from_newer_version(&connection))
}

fn is_intact(database: &Path) -> bool {
    Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|connection| {
            connection.query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))
        })
        .is_ok_and(|result| result == INTEGRITY_OK)
}

pub fn apply_staged_restore(
    staging: &Path,
    database: &Path,
    config: &Path,
) -> Result<bool, BackupError> {
    let staged_database = staging.join(DATABASE_ENTRY);
    if !staged_database.is_file() {
        return Ok(false);
    }
    for suffix in SQLITE_SIDECAR_SUFFIXES {
        let _ = fs::remove_file(sidecar_path(database, suffix));
    }
    move_file(&staged_database, database)?;
    let staged_config = staging.join(CONFIG_ENTRY);
    if staged_config.is_file() {
        move_file(&staged_config, config)?;
    }
    fs::remove_dir_all(staging)?;
    Ok(true)
}

fn sidecar_path(database: &Path, suffix: &str) -> PathBuf {
    let mut name = database.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn move_file(from: &Path, to: &Path) -> Result<(), BackupError> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(from, to)?;
    fs::remove_file(from)?;
    Ok(())
}
