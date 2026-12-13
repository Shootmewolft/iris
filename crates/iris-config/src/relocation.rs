use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const COMPANION_SUFFIXES: [&str; 2] = ["-wal", "-shm"];
const COPY_SUFFIX: &str = ".moving";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RelocationError {
    #[error("a database already exists at the target")]
    TargetExists,
    #[error("the target folder does not exist")]
    InvalidTarget,
    #[error("the database to move no longer exists")]
    MissingSource,
    #[error("the copied database could not be opened")]
    Unverified,
    #[error("the database could not be copied")]
    Io,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingMove {
    pub from: PathBuf,
    pub to: PathBuf,
}

pub fn stage_database_move(pending: &Path, from: &Path, to: &Path) -> Result<(), RelocationError> {
    if !to.parent().is_some_and(Path::is_dir) {
        return Err(RelocationError::InvalidTarget);
    }
    if to.exists() {
        return Err(RelocationError::TargetExists);
    }
    if !from.is_file() {
        return Err(RelocationError::MissingSource);
    }
    let staged = PendingMove {
        from: from.to_path_buf(),
        to: to.to_path_buf(),
    };
    let text = toml::to_string(&staged).map_err(|_| RelocationError::Io)?;
    let directory = pending.parent().ok_or(RelocationError::Io)?;
    fs::create_dir_all(directory).map_err(|_| RelocationError::Io)?;
    let mut file = tempfile::NamedTempFile::new_in(directory).map_err(|_| RelocationError::Io)?;
    file.write_all(text.as_bytes())
        .map_err(|_| RelocationError::Io)?;
    file.persist(pending).map_err(|_| RelocationError::Io)?;
    Ok(())
}

pub fn pending_database_move(pending: &Path) -> Option<PendingMove> {
    let text = fs::read_to_string(pending).ok()?;
    toml::from_str(&text).ok()
}

pub fn apply_database_move(
    pending: &Path,
    verify: impl FnOnce(&Path) -> bool,
) -> Result<Option<PathBuf>, RelocationError> {
    let Some(staged) = pending_database_move(pending) else {
        return Ok(None);
    };
    if !staged.from.is_file() {
        let _ = fs::remove_file(pending);
        return Err(RelocationError::MissingSource);
    }
    if let Err(error) = copy_with_companions(&staged.from, &staged.to) {
        discard(&staged.to);
        let _ = fs::remove_file(pending);
        return Err(error);
    }
    if !verify(&staged.to) {
        discard(&staged.to);
        let _ = fs::remove_file(pending);
        return Err(RelocationError::Unverified);
    }
    Ok(Some(staged.to))
}

pub fn finish_database_move(pending: &Path) -> Result<(), RelocationError> {
    let Some(staged) = pending_database_move(pending) else {
        return Ok(());
    };
    discard(&staged.from);
    fs::remove_file(pending).map_err(|_| RelocationError::Io)
}

fn copy_with_companions(from: &Path, to: &Path) -> Result<(), RelocationError> {
    copy_replacing(from, to)?;
    for suffix in COMPANION_SUFFIXES {
        let source = with_suffix(from, suffix);
        let target = with_suffix(to, suffix);
        if source.is_file() {
            copy_replacing(&source, &target)?;
        } else {
            let _ = fs::remove_file(&target);
        }
    }
    Ok(())
}

fn copy_replacing(from: &Path, to: &Path) -> Result<(), RelocationError> {
    let partial = with_suffix(to, COPY_SUFFIX);
    fs::copy(from, &partial).map_err(|_| RelocationError::Io)?;
    fs::rename(&partial, to).map_err(|_| {
        let _ = fs::remove_file(&partial);
        RelocationError::Io
    })
}

fn discard(database: &Path) {
    let _ = fs::remove_file(database);
    for suffix in COMPANION_SUFFIXES {
        let _ = fs::remove_file(with_suffix(database, suffix));
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}
