use iris_domain::engine::Tier;
use iris_domain::hardware::{GpuInfo, GpuKind, HardwareProfile, Recommendation, recommend_tier};

const GB: u64 = 1_000_000_000;
const LAPTOP_CORES: u32 = 8;
const AMPLE_DISK: u64 = 200 * GB;

fn profile(
    total_ram: u64,
    available_ram: u64,
    gpu: Option<GpuInfo>,
    free_disk: Option<u64>,
) -> HardwareProfile {
    HardwareProfile {
        total_ram_bytes: total_ram,
        available_ram_bytes: available_ram,
        cpu_logical_cores: LAPTOP_CORES,
        gpu,
        free_disk_bytes: free_disk,
    }
}

fn integrated(reported_vram: Option<u64>) -> GpuInfo {
    GpuInfo {
        name: "AMD 0x1506".to_owned(),
        kind: GpuKind::Integrated,
        dedicated_vram_bytes: reported_vram,
    }
}

fn discrete(vram: Option<u64>) -> GpuInfo {
    GpuInfo {
        name: "NVIDIA 0x2504".to_owned(),
        kind: GpuKind::Discrete,
        dedicated_vram_bytes: vram,
    }
}

fn expected(recommended: Option<Tier>, fitting: &[Tier]) -> Recommendation {
    Recommendation {
        recommended,
        fitting: fitting.to_vec(),
    }
}

#[test]
fn laptop_with_16_gb_shared_igpu_recommends_medium_while_high_fits() {
    let laptop = profile(
        16 * GB,
        7 * GB,
        Some(integrated(Some(GB / 2))),
        Some(AMPLE_DISK),
    );

    assert_eq!(
        recommend_tier(&laptop),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium, Tier::High])
    );
}

#[test]
fn integrated_gpu_reported_vram_is_ignored_because_it_shares_system_ram() {
    let laptop = profile(
        16 * GB,
        7 * GB,
        Some(integrated(Some(12 * GB))),
        Some(AMPLE_DISK),
    );

    assert_eq!(
        recommend_tier(&laptop),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium, Tier::High])
    );
}

#[test]
fn eight_gb_without_gpu_recommends_medium_and_excludes_high() {
    let small = profile(8 * GB, 5 * GB, None, Some(AMPLE_DISK));

    assert_eq!(
        recommend_tier(&small),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium])
    );
}

#[test]
fn eight_gb_with_little_available_ram_recommends_basic() {
    let busy = profile(8 * GB, 3 * GB / 2, None, Some(AMPLE_DISK));

    assert_eq!(
        recommend_tier(&busy),
        expected(Some(Tier::Basic), &[Tier::Basic, Tier::Medium])
    );
}

#[test]
fn thirty_two_gb_with_12_gb_discrete_vram_recommends_max() {
    let desktop = profile(
        32 * GB,
        20 * GB,
        Some(discrete(Some(12 * GB))),
        Some(AMPLE_DISK),
    );

    assert_eq!(
        recommend_tier(&desktop),
        expected(
            Some(Tier::Max),
            &[Tier::Basic, Tier::Medium, Tier::High, Tier::Max]
        )
    );
}

#[test]
fn discrete_gpu_with_6_gb_vram_recommends_high() {
    let gaming = profile(
        16 * GB,
        8 * GB,
        Some(discrete(Some(6 * GB))),
        Some(AMPLE_DISK),
    );

    assert_eq!(
        recommend_tier(&gaming),
        expected(Some(Tier::High), &[Tier::Basic, Tier::Medium, Tier::High])
    );
}

#[test]
fn thirty_two_gb_without_gpu_fits_max_but_recommends_medium_for_speed() {
    let workstation = profile(32 * GB, 20 * GB, None, Some(AMPLE_DISK));

    assert_eq!(
        recommend_tier(&workstation),
        expected(
            Some(Tier::Medium),
            &[Tier::Basic, Tier::Medium, Tier::High, Tier::Max]
        )
    );
}

#[test]
fn discrete_gpu_too_small_for_a_tier_falls_back_to_system_ram() {
    let old = profile(
        16 * GB,
        8 * GB,
        Some(discrete(Some(2 * GB))),
        Some(AMPLE_DISK),
    );

    assert_eq!(
        recommend_tier(&old),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium, Tier::High])
    );
}

#[test]
fn discrete_gpu_with_unknown_vram_uses_system_ram() {
    let unknown = profile(16 * GB, 8 * GB, Some(discrete(None)), Some(AMPLE_DISK));

    assert_eq!(
        recommend_tier(&unknown),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium, Tier::High])
    );
}

#[test]
fn tier_without_disk_space_for_its_download_is_excluded() {
    let full_disk = profile(
        32 * GB,
        20 * GB,
        Some(discrete(Some(12 * GB))),
        Some(5 * GB),
    );

    assert_eq!(
        recommend_tier(&full_disk),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium])
    );
}

#[test]
fn no_tier_fits_when_disk_cannot_hold_even_basic() {
    let no_space = profile(16 * GB, 7 * GB, None, Some(GB / 2));

    assert_eq!(recommend_tier(&no_space), expected(None, &[]));
}

#[test]
fn unknown_free_disk_does_not_exclude_tiers() {
    let unknown_disk = profile(16 * GB, 7 * GB, None, None);

    assert_eq!(
        recommend_tier(&unknown_disk),
        expected(Some(Tier::Medium), &[Tier::Basic, Tier::Medium, Tier::High])
    );
}
