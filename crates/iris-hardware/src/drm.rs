use iris_domain::hardware::{GpuInfo, GpuKind};

pub const AMD_VENDOR_ID: u16 = 0x1002;
pub const NVIDIA_VENDOR_ID: u16 = 0x10de;
pub const INTEL_VENDOR_ID: u16 = 0x8086;
pub const AMD_DISCRETE_MIN_VRAM_BYTES: u64 = 4 * 1024 * 1024 * 1024;

const AMD_LABEL: &str = "AMD";
const NVIDIA_LABEL: &str = "NVIDIA";
const INTEL_LABEL: &str = "Intel";
const HEX_PREFIX: &str = "0x";
const HEX_RADIX: u32 = 16;
const BOOT_VGA_ACTIVE: &str = "1";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DrmCardFiles {
    pub vendor: Option<String>,
    pub device: Option<String>,
    pub vram_total: Option<String>,
    pub boot_vga: Option<String>,
    pub product_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrmCard {
    pub gpu: GpuInfo,
    pub boot_vga: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GpuVendor {
    Amd,
    Nvidia,
    Intel,
    Other(u16),
}

impl GpuVendor {
    fn from_id(id: u16) -> Self {
        match id {
            AMD_VENDOR_ID => Self::Amd,
            NVIDIA_VENDOR_ID => Self::Nvidia,
            INTEL_VENDOR_ID => Self::Intel,
            other => Self::Other(other),
        }
    }

    fn label(self) -> String {
        match self {
            Self::Amd => AMD_LABEL.to_owned(),
            Self::Nvidia => NVIDIA_LABEL.to_owned(),
            Self::Intel => INTEL_LABEL.to_owned(),
            Self::Other(id) => format!("{HEX_PREFIX}{id:04x}"),
        }
    }

    fn kind(self, vram: Option<u64>) -> GpuKind {
        match self {
            Self::Nvidia => GpuKind::Discrete,
            Self::Amd if vram.is_some_and(|bytes| bytes >= AMD_DISCRETE_MIN_VRAM_BYTES) => {
                GpuKind::Discrete
            }
            Self::Amd | Self::Intel | Self::Other(_) => GpuKind::Integrated,
        }
    }
}

pub fn parse_card(files: &DrmCardFiles) -> Option<DrmCard> {
    let vendor = GpuVendor::from_id(parse_hex_id(files.vendor.as_deref()?)?);
    let vram = files
        .vram_total
        .as_deref()
        .and_then(|raw| raw.trim().parse::<u64>().ok());
    let name = product_name(files).unwrap_or_else(|| fallback_name(vendor, files));
    Some(DrmCard {
        gpu: GpuInfo {
            name,
            kind: vendor.kind(vram),
            dedicated_vram_bytes: vram,
        },
        boot_vga: files
            .boot_vga
            .as_deref()
            .is_some_and(|raw| raw.trim() == BOOT_VGA_ACTIVE),
    })
}

pub fn select_gpu(cards: Vec<DrmCard>) -> Option<GpuInfo> {
    let best_discrete = cards
        .iter()
        .filter(|card| card.gpu.kind == GpuKind::Discrete)
        .max_by_key(|card| card.gpu.dedicated_vram_bytes.unwrap_or_default())
        .cloned();
    best_discrete
        .or_else(|| cards.iter().find(|card| card.boot_vga).cloned())
        .or_else(|| cards.into_iter().next())
        .map(|card| card.gpu)
}

fn parse_hex_id(raw: &str) -> Option<u16> {
    let trimmed = raw.trim();
    let digits = trimmed.strip_prefix(HEX_PREFIX).unwrap_or(trimmed);
    u16::from_str_radix(digits, HEX_RADIX).ok()
}

fn product_name(files: &DrmCardFiles) -> Option<String> {
    files
        .product_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

fn fallback_name(vendor: GpuVendor, files: &DrmCardFiles) -> String {
    let device = files.device.as_deref().map(str::trim).unwrap_or_default();
    format!("{} {device}", vendor.label()).trim().to_owned()
}
