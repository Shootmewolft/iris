#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use iris_config::relocation::{
    RelocationError, apply_database_move, finish_database_move, pending_database_move,
    stage_database_move,
};

struct Layout {
    _dir: tempfile::TempDir,
    pending: PathBuf,
    from: PathBuf,
    to: PathBuf,
}

const DATABASE: &[u8] = b"sqlite main file";
const WAL: &[u8] = b"sqlite wal";

fn layout() -> Layout {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old");
    let new = dir.path().join("new");
    fs::create_dir_all(&old).unwrap();
    fs::create_dir_all(&new).unwrap();
    let from = old.join("library.db");
    fs::write(&from, DATABASE).unwrap();
    fs::write(old.join("library.db-wal"), WAL).unwrap();
    Layout {
        pending: dir.path().join("database-move.toml"),
        to: new.join("library.db"),
        from,
        _dir: dir,
    }
}

fn wal_of(database: &Path) -> PathBuf {
    let mut name = database.as_os_str().to_owned();
    name.push("-wal");
    PathBuf::from(name)
}

#[test]
fn staging_records_the_move_without_touching_the_database() {
    let layout = layout();
    stage_database_move(&layout.pending, &layout.from, &layout.to).unwrap();
    let pending = pending_database_move(&layout.pending).unwrap();
    assert_eq!(pending.from, layout.from);
    assert_eq!(pending.to, layout.to);
    assert_eq!(fs::read(&layout.from).unwrap(), DATABASE);
    assert!(!layout.to.exists());
}

#[test]
fn staging_refuses_an_existing_target_or_a_missing_folder() {
    let layout = layout();
    fs::write(&layout.to, b"other").unwrap();
    assert_eq!(
        stage_database_move(&layout.pending, &layout.from, &layout.to),
        Err(RelocationError::TargetExists)
    );
    let nowhere = layout
        .from
        .parent()
        .unwrap()
        .join("missing")
        .join("library.db");
    assert_eq!(
        stage_database_move(&layout.pending, &layout.from, &nowhere),
        Err(RelocationError::InvalidTarget)
    );
    assert!(!layout.pending.exists());
}

#[test]
fn nothing_staged_means_nothing_to_apply() {
    let layout = layout();
    assert_eq!(apply_database_move(&layout.pending, |_| true), Ok(None));
}

#[test]
fn applying_copies_first_and_keeps_the_old_database_until_finished() {
    let layout = layout();
    stage_database_move(&layout.pending, &layout.from, &layout.to).unwrap();
    let mut verified = None;
    let moved = apply_database_move(&layout.pending, |candidate| {
        verified = Some(candidate.to_path_buf());
        true
    })
    .unwrap();
    assert_eq!(moved, Some(layout.to.clone()));
    assert_eq!(verified, Some(layout.to.clone()));
    assert_eq!(fs::read(&layout.to).unwrap(), DATABASE);
    assert_eq!(fs::read(wal_of(&layout.to)).unwrap(), WAL);
    assert_eq!(fs::read(&layout.from).unwrap(), DATABASE);

    finish_database_move(&layout.pending).unwrap();
    assert!(!layout.from.exists());
    assert!(!wal_of(&layout.from).exists());
    assert!(!layout.pending.exists());
    assert_eq!(fs::read(&layout.to).unwrap(), DATABASE);
}

#[test]
fn a_copy_that_does_not_open_is_discarded_and_the_old_database_stays() {
    let layout = layout();
    stage_database_move(&layout.pending, &layout.from, &layout.to).unwrap();
    assert_eq!(
        apply_database_move(&layout.pending, |_| false),
        Err(RelocationError::Unverified)
    );
    assert!(!layout.to.exists());
    assert!(!wal_of(&layout.to).exists());
    assert!(!layout.pending.exists());
    assert_eq!(fs::read(&layout.from).unwrap(), DATABASE);
    assert_eq!(fs::read(wal_of(&layout.from)).unwrap(), WAL);
}

#[test]
fn an_interrupted_move_is_redone_from_the_old_database() {
    let layout = layout();
    stage_database_move(&layout.pending, &layout.from, &layout.to).unwrap();
    fs::write(&layout.to, b"partial").unwrap();
    assert_eq!(
        apply_database_move(&layout.pending, |_| true),
        Ok(Some(layout.to.clone()))
    );
    assert_eq!(fs::read(&layout.to).unwrap(), DATABASE);
}

#[test]
fn a_vanished_source_cancels_the_move() {
    let layout = layout();
    stage_database_move(&layout.pending, &layout.from, &layout.to).unwrap();
    fs::remove_file(&layout.from).unwrap();
    assert_eq!(
        apply_database_move(&layout.pending, |_| true),
        Err(RelocationError::MissingSource)
    );
    assert!(!layout.pending.exists());
    assert!(!layout.to.exists());
}
