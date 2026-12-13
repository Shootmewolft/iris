use std::fs;
use std::path::{Path, PathBuf};

use crate::drm::{DrmCard, DrmCardFiles, parse_card};

const DRM_CLASS_DIR: &str = "/sys/class/drm";
const CARD_PREFIX: &str = "card";
const DEVICE_DIR: &str = "device";
const VENDOR_FILE: &str = "vendor";
const DEVICE_FILE: &str = "device";
const VRAM_TOTAL_FILE: &str = "mem_info_vram_total";
const BOOT_VGA_FILE: &str = "boot_vga";
const PRODUCT_NAME_FILE: &str = "product_name";

pub(crate) fn read_cards() -> Vec<DrmCard> {
    let Ok(entries) = fs::read_dir(DRM_CLASS_DIR) else {
        return Vec::new();
    };
    let mut card_dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| is_card_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .collect();
    card_dirs.sort();
    card_dirs
        .iter()
        .filter_map(|dir| parse_card(&read_files(&dir.join(DEVICE_DIR))))
        .collect()
}

fn is_card_name(name: &str) -> bool {
    name.strip_prefix(CARD_PREFIX)
        .is_some_and(|index| !index.is_empty() && index.chars().all(|c| c.is_ascii_digit()))
}

fn read_files(device_dir: &Path) -> DrmCardFiles {
    let read = |file: &str| fs::read_to_string(device_dir.join(file)).ok();
    DrmCardFiles {
        vendor: read(VENDOR_FILE),
        device: read(DEVICE_FILE),
        vram_total: read(VRAM_TOTAL_FILE),
        boot_vga: read(BOOT_VGA_FILE),
        product_name: read(PRODUCT_NAME_FILE),
    }
}
