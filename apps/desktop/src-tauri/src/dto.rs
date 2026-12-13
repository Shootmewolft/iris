use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use iris_app::export::ExportSummary;
use iris_app::{
    BlockState, BlockView, DocumentOverview, OutlineHeading, SectionOverview, SectionProgress,
    SectionView,
};
use iris_config::{Config, EngineOrigin, PromptStyle, TextSize, ThemeSetting};
use iris_domain::book::{ExportFormat, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::events::FailureReason;
use iris_domain::library::{DocumentRecord, RenderedPage, SectionKind};
use iris_domain::translation::{Display, Provenance};
use iris_engines::discovery::{DiscoveredServer, LocalProvider};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DocumentDto {
    pub id: i64,
    pub title: Option<String>,
    pub file_name: String,
    pub section_count: u32,
    pub last_section: u32,
    pub source_lang: Option<String>,
    pub target_lang: String,
    pub opened_at: i64,
    pub has_pages: bool,
}

impl From<&DocumentRecord> for DocumentDto {
    fn from(record: &DocumentRecord) -> Self {
        Self {
            id: record.id.0,
            title: record.title.clone(),
            file_name: record
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            section_count: record.section_count,
            last_section: record.last_section,
            source_lang: record
                .source_lang
                .as_ref()
                .map(|code| code.as_str().to_owned()),
            target_lang: record.target_lang.as_str().to_owned(),
            has_pages: record.section_kind == SectionKind::Page,
            opened_at: record.opened_at.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum BlockKindDto {
    Heading,
    Paragraph,
    ListItem,
    Caption,
    Footnote,
    Quote,
    Table,
    Figure,
    Code,
    Formula,
    Reference,
}

impl From<BlockKind> for BlockKindDto {
    fn from(kind: BlockKind) -> Self {
        match kind {
            BlockKind::Heading => Self::Heading,
            BlockKind::Paragraph => Self::Paragraph,
            BlockKind::ListItem => Self::ListItem,
            BlockKind::Caption => Self::Caption,
            BlockKind::Footnote => Self::Footnote,
            BlockKind::Quote => Self::Quote,
            BlockKind::Table => Self::Table,
            BlockKind::Figure => Self::Figure,
            BlockKind::Code => Self::Code,
            BlockKind::Formula => Self::Formula,
            BlockKind::Reference => Self::Reference,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DisplayDto {
    Source,
    Translated { text: String, engine: String },
    Edited { text: String },
    Stale { text: String, engine: String },
}

impl From<&Display> for DisplayDto {
    fn from(display: &Display) -> Self {
        match display {
            Display::Source => Self::Source,
            Display::Translated { text, engine } => Self::Translated {
                text: text.clone(),
                engine: engine.as_str().to_owned(),
            },
            Display::UserEdit { text } => Self::Edited { text: text.clone() },
            Display::Stale { text, engine } => Self::Stale {
                text: text.clone(),
                engine: engine.as_str().to_owned(),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum FailureDto {
    EngineUnavailable,
    Timeout,
    InvalidOutput,
    Rejected,
    Storage,
}

impl From<FailureReason> for FailureDto {
    fn from(reason: FailureReason) -> Self {
        match reason {
            FailureReason::EngineUnavailable => Self::EngineUnavailable,
            FailureReason::Timeout => Self::Timeout,
            FailureReason::InvalidOutput => Self::InvalidOutput,
            FailureReason::Rejected => Self::Rejected,
            FailureReason::Storage => Self::Storage,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum BlockStateDto {
    Untranslatable,
    Queued,
    Translating,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BlockRegionDto {
    pub block_id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl From<&iris_app::BlockRegion> for BlockRegionDto {
    fn from(region: &iris_app::BlockRegion) -> Self {
        Self {
            block_id: region.block_id.0,
            x: region.region.x,
            y: region.region.y,
            width: region.region.width,
            height: region.region.height,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BlockDto {
    pub id: i64,
    pub order: u32,
    pub kind: BlockKindDto,
    pub source: String,
    pub display: DisplayDto,
    pub state: BlockStateDto,
    pub failure: Option<FailureDto>,
    pub provenance: Option<ProvenanceDto>,
    pub edited_at: Option<i64>,
    pub ocr_confidence: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceDto {
    pub engine: String,
    pub prompt_version: u32,
    pub duration_ms: u64,
}

impl From<&Provenance> for ProvenanceDto {
    fn from(provenance: &Provenance) -> Self {
        Self {
            engine: provenance.engine.as_str().to_owned(),
            prompt_version: provenance.prompt_version.0,
            duration_ms: provenance.duration_ms,
        }
    }
}

impl From<&BlockView> for BlockDto {
    fn from(view: &BlockView) -> Self {
        let (state, failure) = match view.state {
            BlockState::Untranslatable => (BlockStateDto::Untranslatable, None),
            BlockState::Queued => (BlockStateDto::Queued, None),
            BlockState::Translating => (BlockStateDto::Translating, None),
            BlockState::Done => (BlockStateDto::Done, None),
            BlockState::Failed(reason) => (BlockStateDto::Failed, Some(reason.into())),
        };
        Self {
            id: view.block.id.0,
            order: view.block.order,
            kind: view.block.kind.into(),
            source: view.block.text.clone(),
            display: (&view.display).into(),
            state,
            failure,
            provenance: view.provenance.as_ref().map(Into::into),
            edited_at: view.edited_at.map(|edited_at| edited_at.0),
            ocr_confidence: view.block.ocr_confidence,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SectionDto {
    pub document: DocumentDto,
    pub section: u32,
    pub blocks: Vec<BlockDto>,
    pub ocr_flag_below: f32,
}

impl From<&SectionView> for SectionDto {
    fn from(view: &SectionView) -> Self {
        Self {
            document: (&view.document).into(),
            section: view.section,
            blocks: view.blocks.iter().map(Into::into).collect(),
            ocr_flag_below: view.ocr_flag_below,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OutlineHeadingDto {
    pub block_id: i64,
    pub text: String,
    pub translation: Option<String>,
}

impl From<&OutlineHeading> for OutlineHeadingDto {
    fn from(heading: &OutlineHeading) -> Self {
        Self {
            block_id: heading.block_id.0,
            text: heading.text.clone(),
            translation: heading.translation.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SectionProgressDto {
    Unknown,
    Known { translated: u32, translatable: u32 },
}

impl From<SectionProgress> for SectionProgressDto {
    fn from(progress: SectionProgress) -> Self {
        match progress {
            SectionProgress::Unknown => Self::Unknown,
            SectionProgress::Known {
                translated,
                translatable,
            } => Self::Known {
                translated,
                translatable,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SectionOverviewDto {
    pub section: u32,
    pub headings: Vec<OutlineHeadingDto>,
    pub progress: SectionProgressDto,
}

impl From<&SectionOverview> for SectionOverviewDto {
    fn from(overview: &SectionOverview) -> Self {
        Self {
            section: overview.section,
            headings: overview.headings.iter().map(Into::into).collect(),
            progress: overview.progress.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DocumentOverviewDto {
    pub document_id: i64,
    pub sections: Vec<SectionOverviewDto>,
}

impl From<&DocumentOverview> for DocumentOverviewDto {
    fn from(overview: &DocumentOverview) -> Self {
        Self {
            document_id: overview.document_id.0,
            sections: overview.sections.iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum EngineOriginDto {
    Sidecar,
    LmStudio,
    Ollama,
    Custom,
}

impl From<EngineOrigin> for EngineOriginDto {
    fn from(origin: EngineOrigin) -> Self {
        match origin {
            EngineOrigin::Sidecar => Self::Sidecar,
            EngineOrigin::LmStudio => Self::LmStudio,
            EngineOrigin::Ollama => Self::Ollama,
            EngineOrigin::Custom => Self::Custom,
        }
    }
}

impl From<EngineOriginDto> for EngineOrigin {
    fn from(origin: EngineOriginDto) -> Self {
        match origin {
            EngineOriginDto::Sidecar => Self::Sidecar,
            EngineOriginDto::LmStudio => Self::LmStudio,
            EngineOriginDto::Ollama => Self::Ollama,
            EngineOriginDto::Custom => Self::Custom,
        }
    }
}

impl From<LocalProvider> for EngineOriginDto {
    fn from(provider: LocalProvider) -> Self {
        match provider {
            LocalProvider::LmStudio => Self::LmStudio,
            LocalProvider::Ollama => Self::Ollama,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PromptStyleDto {
    HyMt,
    Generic,
}

impl From<PromptStyleDto> for PromptStyle {
    fn from(style: PromptStyleDto) -> Self {
        match style {
            PromptStyleDto::HyMt => Self::HyMt,
            PromptStyleDto::Generic => Self::Generic,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredServerDto {
    pub origin: EngineOriginDto,
    pub base_url: String,
    pub models: Vec<String>,
}

impl From<&DiscoveredServer> for DiscoveredServerDto {
    fn from(server: &DiscoveredServer) -> Self {
        Self {
            origin: server.provider.into(),
            base_url: server.base_url.clone(),
            models: server.models.clone(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EngineChoiceDto {
    pub origin: EngineOriginDto,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub gguf_path: Option<String>,
    pub prompt_style: PromptStyleDto,
    pub target_lang: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum EnginePhaseDto {
    NotConfigured,
    Starting,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatusDto {
    pub phase: EnginePhaseDto,
    pub origin: Option<EngineOriginDto>,
    pub engine_id: Option<String>,
    pub model: Option<String>,
    pub tier: Option<crate::dto_models::TierDto>,
    pub device: Option<crate::dto_reader::EngineDeviceDto>,
    pub target_lang: String,
    pub developer_mode: bool,
    pub basic_fallback: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ThemeDto {
    System,
    Light,
    Sepia,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TextSizeDto {
    Small,
    Medium,
    Large,
    ExtraLarge,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub ui_language: Option<String>,
    pub target_lang: String,
    pub theme: ThemeDto,
    pub text_size: TextSizeDto,
}

impl From<ThemeSetting> for ThemeDto {
    fn from(theme: ThemeSetting) -> Self {
        match theme {
            ThemeSetting::System => Self::System,
            ThemeSetting::Light => Self::Light,
            ThemeSetting::Sepia => Self::Sepia,
            ThemeSetting::Dark => Self::Dark,
        }
    }
}

impl From<ThemeDto> for ThemeSetting {
    fn from(theme: ThemeDto) -> Self {
        match theme {
            ThemeDto::System => Self::System,
            ThemeDto::Light => Self::Light,
            ThemeDto::Sepia => Self::Sepia,
            ThemeDto::Dark => Self::Dark,
        }
    }
}

impl From<TextSize> for TextSizeDto {
    fn from(size: TextSize) -> Self {
        match size {
            TextSize::Small => Self::Small,
            TextSize::Medium => Self::Medium,
            TextSize::Large => Self::Large,
            TextSize::ExtraLarge => Self::ExtraLarge,
        }
    }
}

impl From<TextSizeDto> for TextSize {
    fn from(size: TextSizeDto) -> Self {
        match size {
            TextSizeDto::Small => Self::Small,
            TextSizeDto::Medium => Self::Medium,
            TextSizeDto::Large => Self::Large,
            TextSizeDto::ExtraLarge => Self::ExtraLarge,
        }
    }
}

impl From<&Config> for SettingsDto {
    fn from(config: &Config) -> Self {
        Self {
            ui_language: config
                .language
                .ui
                .as_ref()
                .map(|code| code.as_str().to_owned()),
            target_lang: config.language.target.as_str().to_owned(),
            theme: config.appearance.theme.into(),
            text_size: config.appearance.text_size.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PageImageDto {
    pub data_url: String,
    pub width_px: u32,
    pub height_px: u32,
}

const PNG_DATA_URL_PREFIX: &str = "data:image/png;base64,";

impl From<&RenderedPage> for PageImageDto {
    fn from(page: &RenderedPage) -> Self {
        Self {
            data_url: format!("{PNG_DATA_URL_PREFIX}{}", BASE64_STANDARD.encode(&page.png)),
            width_px: page.width_px,
            height_px: page.height_px,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormatDto {
    Markdown,
    Html,
    Epub,
    Pdf,
}

impl From<ExportFormatDto> for ExportFormat {
    fn from(format: ExportFormatDto) -> Self {
        match format {
            ExportFormatDto::Markdown => Self::Markdown,
            ExportFormatDto::Html => Self::Html,
            ExportFormatDto::Epub => Self::Epub,
            ExportFormatDto::Pdf => Self::Pdf,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ExportLayoutDto {
    TranslationOnly,
    Bilingual,
}

impl From<ExportLayoutDto> for ExportLayout {
    fn from(layout: ExportLayoutDto) -> Self {
        match layout {
            ExportLayoutDto::TranslationOnly => Self::TranslationOnly,
            ExportLayoutDto::Bilingual => Self::Bilingual,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportSummaryDto {
    pub blocks: u32,
    pub untranslated: u32,
}

impl From<ExportSummary> for ExportSummaryDto {
    fn from(summary: ExportSummary) -> Self {
        Self {
            blocks: summary.blocks,
            untranslated: summary.untranslated,
        }
    }
}
