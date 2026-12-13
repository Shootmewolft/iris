use serde::{Deserialize, Serialize};

use crate::engine::Tier;

pub const BYTES_PER_GB: u64 = 1_000_000_000;
pub const BASIC_MODEL_BYTES: u64 = 300_000_000;
pub const MEDIUM_MODEL_BYTES: u64 = 1_130_000_000;
pub const HIGH_MODEL_BYTES: u64 = 4_620_000_000;
pub const MAX_MODEL_BYTES: u64 = 7_980_000_000;
pub const CONTEXT_HEADROOM_BYTES: u64 = BYTES_PER_GB;
pub const DOWNLOAD_DISK_MARGIN_BYTES: u64 = BYTES_PER_GB;
pub const SHARED_MEMORY_MODEL_SHARE_PERCENT: u64 = 50;
pub const SHARED_MEMORY_RECOMMENDATION_CAP: Tier = Tier::Medium;

const PERCENT_DENOMINATOR: u64 = 100;
const TIERS_ASCENDING: [Tier; 4] = [Tier::Basic, Tier::Medium, Tier::High, Tier::Max];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GpuKind {
    Integrated,
    Discrete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub kind: GpuKind,
    pub dedicated_vram_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub cpu_logical_cores: u32,
    pub gpu: Option<GpuInfo>,
    pub free_disk_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommendation {
    pub recommended: Option<Tier>,
    pub fitting: Vec<Tier>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Placement {
    DedicatedVram,
    SharedMemory,
}

pub fn model_bytes(tier: Tier) -> u64 {
    match tier {
        Tier::Basic => BASIC_MODEL_BYTES,
        Tier::Medium => MEDIUM_MODEL_BYTES,
        Tier::High => HIGH_MODEL_BYTES,
        Tier::Max => MAX_MODEL_BYTES,
    }
}

pub fn working_set_bytes(tier: Tier) -> u64 {
    model_bytes(tier).saturating_add(CONTEXT_HEADROOM_BYTES)
}

pub fn download_bytes_needed(tier: Tier) -> u64 {
    model_bytes(tier).saturating_add(DOWNLOAD_DISK_MARGIN_BYTES)
}

pub fn recommend_tier(profile: &HardwareProfile) -> Recommendation {
    let placed: Vec<(Tier, Placement)> = TIERS_ASCENDING
        .into_iter()
        .filter(|tier| has_disk_for(profile, *tier))
        .filter_map(|tier| placement(profile, tier).map(|place| (tier, place)))
        .collect();
    let comfortable = placed
        .iter()
        .rev()
        .find(|(tier, place)| runs_comfortably(profile, *tier, *place))
        .map(|(tier, _)| *tier);
    let lowest = placed.first().map(|(tier, _)| *tier);
    Recommendation {
        recommended: comfortable.or(lowest),
        fitting: placed.into_iter().map(|(tier, _)| tier).collect(),
    }
}

fn has_disk_for(profile: &HardwareProfile, tier: Tier) -> bool {
    profile
        .free_disk_bytes
        .is_none_or(|free| free >= download_bytes_needed(tier))
}

fn placement(profile: &HardwareProfile, tier: Tier) -> Option<Placement> {
    let needed = working_set_bytes(tier);
    if dedicated_vram(profile).is_some_and(|vram| vram >= needed) {
        Some(Placement::DedicatedVram)
    } else if shared_memory_budget(profile) >= needed {
        Some(Placement::SharedMemory)
    } else {
        None
    }
}

fn dedicated_vram(profile: &HardwareProfile) -> Option<u64> {
    profile
        .gpu
        .as_ref()
        .filter(|gpu| gpu.kind == GpuKind::Discrete)
        .and_then(|gpu| gpu.dedicated_vram_bytes)
}

fn shared_memory_budget(profile: &HardwareProfile) -> u64 {
    profile.total_ram_bytes / PERCENT_DENOMINATOR * SHARED_MEMORY_MODEL_SHARE_PERCENT
}

fn runs_comfortably(profile: &HardwareProfile, tier: Tier, place: Placement) -> bool {
    match place {
        Placement::DedicatedVram => true,
        Placement::SharedMemory => {
            tier <= SHARED_MEMORY_RECOMMENDATION_CAP
                && profile.available_ram_bytes >= working_set_bytes(tier)
        }
    }
}
