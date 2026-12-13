use iris_domain::hardware::{GpuInfo, GpuKind};
use iris_hardware::drm::{DrmCard, DrmCardFiles, parse_card, select_gpu};

const RADEON_610M_VRAM: u64 = 536_870_912;
const RTX_VRAM: u64 = 12_884_901_888;
const RX_VRAM: u64 = 8_589_934_592;

fn files(vendor: &str, device: &str, vram: Option<&str>, boot_vga: &str) -> DrmCardFiles {
    DrmCardFiles {
        vendor: Some(vendor.to_owned()),
        device: Some(device.to_owned()),
        vram_total: vram.map(str::to_owned),
        boot_vga: Some(boot_vga.to_owned()),
        product_name: None,
    }
}

fn card(name: &str, kind: GpuKind, vram: Option<u64>, boot_vga: bool) -> DrmCard {
    DrmCard {
        gpu: GpuInfo {
            name: name.to_owned(),
            kind,
            dedicated_vram_bytes: vram,
        },
        boot_vga,
    }
}

#[test]
fn amd_apu_with_small_carve_out_is_integrated() {
    let radeon_610m = files("0x1002\n", "0x1506\n", Some("536870912\n"), "1\n");

    assert_eq!(
        parse_card(&radeon_610m),
        Some(card(
            "AMD 0x1506",
            GpuKind::Integrated,
            Some(RADEON_610M_VRAM),
            true
        ))
    );
}

#[test]
fn amd_card_with_large_vram_is_discrete_and_uses_product_name() {
    let mut rx = files("0x1002\n", "0x73df\n", Some("8589934592\n"), "0\n");
    rx.product_name = Some("AMD Radeon RX 6700 XT\n".to_owned());

    assert_eq!(
        parse_card(&rx),
        Some(card(
            "AMD Radeon RX 6700 XT",
            GpuKind::Discrete,
            Some(RX_VRAM),
            false
        ))
    );
}

#[test]
fn nvidia_card_without_vram_file_is_discrete_with_unknown_vram() {
    let rtx = files("0x10de\n", "0x2504\n", None, "1\n");

    assert_eq!(
        parse_card(&rtx),
        Some(card("NVIDIA 0x2504", GpuKind::Discrete, None, true))
    );
}

#[test]
fn intel_card_is_integrated() {
    let iris_xe = files("0x8086\n", "0x9a49\n", None, "1\n");

    assert_eq!(
        parse_card(&iris_xe),
        Some(card("Intel 0x9a49", GpuKind::Integrated, None, true))
    );
}

#[test]
fn unknown_vendor_is_integrated_and_named_by_ids() {
    let bmc = files("0x1a03\n", "0x2000\n", None, "1\n");

    assert_eq!(
        parse_card(&bmc),
        Some(card("0x1a03 0x2000", GpuKind::Integrated, None, true))
    );
}

#[test]
fn card_without_vendor_is_skipped() {
    let broken = DrmCardFiles::default();

    assert_eq!(parse_card(&broken), None);
}

#[test]
fn card_with_malformed_vendor_is_skipped() {
    let broken = files("garbage\n", "0x1506\n", None, "1\n");

    assert_eq!(parse_card(&broken), None);
}

#[test]
fn malformed_vram_is_treated_as_unknown() {
    let odd = files("0x1002\n", "0x1506\n", Some("n/a\n"), "1\n");

    assert_eq!(
        parse_card(&odd),
        Some(card("AMD 0x1506", GpuKind::Integrated, None, true))
    );
}

#[test]
fn selection_prefers_discrete_gpu_with_most_vram() {
    let cards = vec![
        card(
            "AMD 0x1506",
            GpuKind::Integrated,
            Some(RADEON_610M_VRAM),
            true,
        ),
        card("AMD 0x73df", GpuKind::Discrete, Some(RX_VRAM), false),
        card("NVIDIA 0x2504", GpuKind::Discrete, Some(RTX_VRAM), false),
    ];

    assert_eq!(
        select_gpu(cards),
        Some(GpuInfo {
            name: "NVIDIA 0x2504".to_owned(),
            kind: GpuKind::Discrete,
            dedicated_vram_bytes: Some(RTX_VRAM),
        })
    );
}

#[test]
fn selection_without_discrete_gpu_prefers_boot_vga() {
    let cards = vec![
        card("0x1a03 0x2000", GpuKind::Integrated, None, false),
        card("Intel 0x9a49", GpuKind::Integrated, None, true),
    ];

    assert_eq!(
        select_gpu(cards).map(|gpu| gpu.name),
        Some("Intel 0x9a49".to_owned())
    );
}

#[test]
fn selection_without_boot_vga_takes_first_card() {
    let cards = vec![
        card("Intel 0x9a49", GpuKind::Integrated, None, false),
        card("0x1a03 0x2000", GpuKind::Integrated, None, false),
    ];

    assert_eq!(
        select_gpu(cards).map(|gpu| gpu.name),
        Some("Intel 0x9a49".to_owned())
    );
}

#[test]
fn selection_of_no_cards_is_none() {
    assert_eq!(select_gpu(Vec::new()), None);
}
