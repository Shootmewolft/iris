pub mod disk;
pub mod drm;

#[cfg(target_os = "linux")]
mod sysfs;

use std::path::{Path, PathBuf};

use iris_domain::hardware::{GpuInfo, HardwareProfile};
use iris_domain::ports::HardwareProbe;
use sysinfo::{CpuRefreshKind, Disks, System};

use crate::disk::{MountSpace, free_space_at, resolve_existing};

pub fn detect(models_dir: &Path) -> HardwareProfile {
    let mut system = System::new();
    system.refresh_memory();
    system.refresh_cpu_list(CpuRefreshKind::nothing());
    HardwareProfile {
        total_ram_bytes: system.total_memory(),
        available_ram_bytes: system.available_memory(),
        cpu_logical_cores: u32::try_from(system.cpus().len()).unwrap_or(u32::MAX),
        gpu: detect_gpu(),
        free_disk_bytes: free_disk_bytes(models_dir),
    }
}

pub struct SystemHardware {
    models_dir: PathBuf,
}

impl SystemHardware {
    pub fn new(models_dir: PathBuf) -> Self {
        Self { models_dir }
    }
}

impl HardwareProbe for SystemHardware {
    fn profile(&self) -> HardwareProfile {
        detect(&self.models_dir)
    }
}

fn free_disk_bytes(models_dir: &Path) -> Option<u64> {
    let mounts: Vec<MountSpace> = Disks::new_with_refreshed_list()
        .list()
        .iter()
        .map(|disk| MountSpace {
            mount_point: disk.mount_point().to_path_buf(),
            available_bytes: disk.available_space(),
        })
        .collect();
    free_space_at(&resolve_existing(models_dir), &mounts)
}

#[cfg(target_os = "linux")]
fn detect_gpu() -> Option<GpuInfo> {
    drm::select_gpu(sysfs::read_cards())
}

#[cfg(not(target_os = "linux"))]
fn detect_gpu() -> Option<GpuInfo> {
    None
}
