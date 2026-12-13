use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountSpace {
    pub mount_point: PathBuf,
    pub available_bytes: u64,
}

pub fn free_space_at(path: &Path, mounts: &[MountSpace]) -> Option<u64> {
    mounts
        .iter()
        .filter(|mount| path.starts_with(&mount.mount_point))
        .max_by_key(|mount| mount.mount_point.components().count())
        .map(|mount| mount.available_bytes)
}

pub fn resolve_existing(path: &Path) -> PathBuf {
    path.ancestors()
        .find_map(|ancestor| std::fs::canonicalize(ancestor).ok())
        .unwrap_or_else(|| path.to_path_buf())
}
