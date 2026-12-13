use iris_app::models::{ModelState, ModelStatus, ModelsOverview};
use iris_domain::engine::Tier;
use iris_domain::hardware::{GpuKind, HardwareProfile};
use iris_domain::models::{
    DownloadFailure, LanguageCoverage, ModelFormat, ModelId, ModelLicense, ModelRole,
};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TierDto {
    Basic,
    Medium,
    High,
    Max,
}

impl From<Tier> for TierDto {
    fn from(tier: Tier) -> Self {
        match tier {
            Tier::Basic => Self::Basic,
            Tier::Medium => Self::Medium,
            Tier::High => Self::High,
            Tier::Max => Self::Max,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ModelFormatDto {
    Gguf,
    OpusMt,
}

impl From<ModelFormat> for ModelFormatDto {
    fn from(format: ModelFormat) -> Self {
        match format {
            ModelFormat::Gguf => Self::Gguf,
            ModelFormat::OpusMt => Self::OpusMt,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ModelRoleDto {
    Primary,
    Alternative,
}

impl From<ModelRole> for ModelRoleDto {
    fn from(role: ModelRole) -> Self {
        match role {
            ModelRole::Primary => Self::Primary,
            ModelRole::Alternative => Self::Alternative,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ModelLicenseDto {
    Apache2,
    Mit,
    CcBy4,
}

impl From<ModelLicense> for ModelLicenseDto {
    fn from(license: ModelLicense) -> Self {
        match license {
            ModelLicense::Apache2 => Self::Apache2,
            ModelLicense::Mit => Self::Mit,
            ModelLicense::CcBy4 => Self::CcBy4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ModelStateDto {
    Available,
    Partial {
        downloaded_bytes: u64,
    },
    Downloading {
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    Installed,
}

impl From<ModelState> for ModelStateDto {
    fn from(state: ModelState) -> Self {
        match state {
            ModelState::Available => Self::Available,
            ModelState::Partial { downloaded_bytes } => Self::Partial { downloaded_bytes },
            ModelState::Downloading {
                downloaded_bytes,
                total_bytes,
            } => Self::Downloading {
                downloaded_bytes,
                total_bytes,
            },
            ModelState::Installed => Self::Installed,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguagePairDto {
    pub source: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelDto {
    pub id: String,
    pub display_name: String,
    pub tier: TierDto,
    pub role: ModelRoleDto,
    pub format: ModelFormatDto,
    pub license: ModelLicenseDto,
    pub attribution_required: bool,
    pub size_bytes: u64,
    pub pairs: Option<Vec<LanguagePairDto>>,
    pub supports_pair: bool,
    pub state: ModelStateDto,
    pub fits: bool,
    pub recommended: bool,
    pub preferred: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum GpuKindDto {
    Integrated,
    Discrete,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HardwareDto {
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub cpu_logical_cores: u32,
    pub gpu_name: Option<String>,
    pub gpu_kind: Option<GpuKindDto>,
    pub vram_bytes: Option<u64>,
    pub free_disk_bytes: Option<u64>,
}

impl From<&HardwareProfile> for HardwareDto {
    fn from(profile: &HardwareProfile) -> Self {
        Self {
            total_ram_bytes: profile.total_ram_bytes,
            available_ram_bytes: profile.available_ram_bytes,
            cpu_logical_cores: profile.cpu_logical_cores,
            gpu_name: profile.gpu.as_ref().map(|gpu| gpu.name.clone()),
            gpu_kind: profile.gpu.as_ref().map(|gpu| match gpu.kind {
                GpuKind::Integrated => GpuKindDto::Integrated,
                GpuKind::Discrete => GpuKindDto::Discrete,
            }),
            vram_bytes: profile
                .gpu
                .as_ref()
                .and_then(|gpu| gpu.dedicated_vram_bytes),
            free_disk_bytes: profile.free_disk_bytes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelsOverviewDto {
    pub hardware: HardwareDto,
    pub recommended_tier: Option<TierDto>,
    pub fitting_tiers: Vec<TierDto>,
    pub models: Vec<ModelDto>,
    pub preferred_model: Option<String>,
    pub active_model: Option<String>,
    pub source_lang: String,
    pub target_lang: String,
}

pub struct OverviewContext<'a> {
    pub preferred: Option<&'a ModelId>,
    pub active: Option<&'a ModelId>,
    pub pair: &'a iris_domain::language::LanguagePair,
}

impl ModelsOverviewDto {
    pub fn new(overview: &ModelsOverview, context: &OverviewContext<'_>) -> Self {
        Self {
            hardware: (&overview.hardware).into(),
            recommended_tier: overview.recommendation.recommended.map(Into::into),
            fitting_tiers: overview
                .recommendation
                .fitting
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
            models: overview
                .models
                .iter()
                .map(|status| model_dto(status, context))
                .collect(),
            preferred_model: context.preferred.map(|id| id.as_str().to_owned()),
            active_model: context.active.map(|id| id.as_str().to_owned()),
            source_lang: context.pair.source.as_str().to_owned(),
            target_lang: context.pair.target.as_str().to_owned(),
        }
    }
}

fn model_dto(status: &ModelStatus, context: &OverviewContext<'_>) -> ModelDto {
    let entry = &status.entry;
    ModelDto {
        id: entry.id.as_str().to_owned(),
        display_name: entry.display_name.clone(),
        tier: entry.tier.into(),
        role: entry.role.into(),
        format: entry.format.into(),
        license: entry.license.into(),
        attribution_required: entry.attribution_required(),
        size_bytes: entry.size_bytes,
        pairs: match &entry.languages {
            LanguageCoverage::Multilingual => None,
            LanguageCoverage::Pairs(pairs) => Some(
                pairs
                    .iter()
                    .map(|pair| LanguagePairDto {
                        source: pair.source.as_str().to_owned(),
                        target: pair.target.as_str().to_owned(),
                    })
                    .collect(),
            ),
        },
        supports_pair: entry.supports(context.pair),
        state: status.state.into(),
        fits: status.fits,
        recommended: status.recommended,
        preferred: context.preferred == Some(&entry.id),
        active: context.active == Some(&entry.id),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum DownloadFailureDto {
    UnknownModel,
    NotAllowed,
    NotFound,
    Network,
    Integrity,
    DiskFull,
    Storage,
}

impl From<DownloadFailure> for DownloadFailureDto {
    fn from(failure: DownloadFailure) -> Self {
        match failure {
            DownloadFailure::UnknownModel => Self::UnknownModel,
            DownloadFailure::NotAllowed => Self::NotAllowed,
            DownloadFailure::NotFound => Self::NotFound,
            DownloadFailure::Network => Self::Network,
            DownloadFailure::Integrity => Self::Integrity,
            DownloadFailure::DiskFull => Self::DiskFull,
            DownloadFailure::Storage => Self::Storage,
        }
    }
}
