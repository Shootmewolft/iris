use iris_config::{
    Acceleration, Config, ImageCacheLimit, MAX_CONTEXT_PARAGRAPHS, MAX_CONTEXT_SIZE,
    MAX_GPU_LAYERS, MAX_LOOK_AHEAD, MAX_TEMPERATURE, MAX_THREADS, MAX_UNLOAD_AFTER_MIN,
    MIN_CONTEXT_SIZE, MIN_TEMPERATURE, MIN_THREADS, MIN_UNLOAD_AFTER_MIN, OCR_DPI_CHOICES,
    OcrEngineChoice, OcrFlagBelow, PromptStyle, SkipKind, SourceLanguage,
};
use iris_domain::language::LanguageCode;
use iris_engines::prompt::validate_instructions;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::dto::PromptStyleDto;
use crate::error::ErrorCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AccelerationDto {
    Auto,
    Gpu,
    Cuda,
    Cpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum GpuBackendDto {
    Vulkan,
    Metal,
}

impl GpuBackendDto {
    pub fn bundled() -> Self {
        if cfg!(target_os = "macos") {
            Self::Metal
        } else {
            Self::Vulkan
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ImageCacheLimitDto {
    TwoGb,
    FiveGb,
    Unlimited,
}

impl From<ImageCacheLimit> for ImageCacheLimitDto {
    fn from(limit: ImageCacheLimit) -> Self {
        match limit {
            ImageCacheLimit::TwoGb => Self::TwoGb,
            ImageCacheLimit::FiveGb => Self::FiveGb,
            ImageCacheLimit::Unlimited => Self::Unlimited,
        }
    }
}

impl From<ImageCacheLimitDto> for ImageCacheLimit {
    fn from(limit: ImageCacheLimitDto) -> Self {
        match limit {
            ImageCacheLimitDto::TwoGb => Self::TwoGb,
            ImageCacheLimitDto::FiveGb => Self::FiveGb,
            ImageCacheLimitDto::Unlimited => Self::Unlimited,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum OcrEngineDto {
    Ocrs,
    Tesseract,
}

impl From<OcrEngineChoice> for OcrEngineDto {
    fn from(engine: OcrEngineChoice) -> Self {
        match engine {
            OcrEngineChoice::Ocrs => Self::Ocrs,
            OcrEngineChoice::Tesseract => Self::Tesseract,
        }
    }
}

impl From<OcrEngineDto> for OcrEngineChoice {
    fn from(engine: OcrEngineDto) -> Self {
        match engine {
            OcrEngineDto::Ocrs => Self::Ocrs,
            OcrEngineDto::Tesseract => Self::Tesseract,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum OcrFlagBelowDto {
    Below70,
    Below85,
}

impl From<OcrFlagBelow> for OcrFlagBelowDto {
    fn from(flag: OcrFlagBelow) -> Self {
        match flag {
            OcrFlagBelow::Below70 => Self::Below70,
            OcrFlagBelow::Below85 => Self::Below85,
        }
    }
}

impl From<OcrFlagBelowDto> for OcrFlagBelow {
    fn from(flag: OcrFlagBelowDto) -> Self {
        match flag {
            OcrFlagBelowDto::Below70 => Self::Below70,
            OcrFlagBelowDto::Below85 => Self::Below85,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SkipKindDto {
    Code,
    Formula,
    Urls,
    Bibliography,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ProjectLinkDto {
    Repository,
    Issues,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedSettingsDto {
    pub source_lang: Option<String>,
    pub acceleration: AccelerationDto,
    pub gpu_layers: Option<u32>,
    pub context_size: Option<u32>,
    pub threads: Option<u32>,
    pub temperature: Option<f64>,
    pub unload_after_min: Option<u32>,
    pub look_ahead: u32,
    pub context_paragraphs: u32,
    pub skip: Vec<SkipKindDto>,
    pub instructions: Option<String>,
    pub reader_request: Option<String>,
    pub ocr_dpi: u32,
    pub ocr_engine: OcrEngineDto,
    pub ocr_flag_below: OcrFlagBelowDto,
    pub image_cache: ImageCacheLimitDto,
    pub developer_mode: bool,
    pub allow_lan: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SettingsLimitsDto {
    pub max_gpu_layers: u32,
    pub min_context_size: u32,
    pub max_context_size: u32,
    pub min_threads: u32,
    pub max_threads: u32,
    pub min_temperature: f64,
    pub max_temperature: f64,
    pub min_unload_after_min: u32,
    pub max_unload_after_min: u32,
    pub max_look_ahead: u32,
    pub max_context_paragraphs: u32,
    pub ocr_dpi_choices: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PromptInfoDto {
    pub profile: Option<PromptStyleDto>,
    pub default_instructions: String,
    pub fixed_template: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SettingsInfoDto {
    pub limits: SettingsLimitsDto,
    pub prompt: PromptInfoDto,
    pub pending_database: Option<String>,
    pub pending_models_dir: Option<String>,
    pub gpu_backend: GpuBackendDto,
    pub tesseract_available: bool,
    pub cuda_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFileDto {
    pub path: String,
    pub text: String,
}

impl SettingsLimitsDto {
    pub fn current() -> Self {
        Self {
            max_gpu_layers: MAX_GPU_LAYERS,
            min_context_size: MIN_CONTEXT_SIZE,
            max_context_size: MAX_CONTEXT_SIZE,
            min_threads: MIN_THREADS,
            max_threads: MAX_THREADS,
            min_temperature: MIN_TEMPERATURE,
            max_temperature: MAX_TEMPERATURE,
            min_unload_after_min: MIN_UNLOAD_AFTER_MIN,
            max_unload_after_min: MAX_UNLOAD_AFTER_MIN,
            max_look_ahead: MAX_LOOK_AHEAD,
            max_context_paragraphs: MAX_CONTEXT_PARAGRAPHS,
            ocr_dpi_choices: OCR_DPI_CHOICES.to_vec(),
        }
    }
}

impl From<PromptStyle> for PromptStyleDto {
    fn from(style: PromptStyle) -> Self {
        match style {
            PromptStyle::HyMt => Self::HyMt,
            PromptStyle::Generic => Self::Generic,
        }
    }
}

impl From<Acceleration> for AccelerationDto {
    fn from(acceleration: Acceleration) -> Self {
        match acceleration {
            Acceleration::Auto => Self::Auto,
            Acceleration::Gpu => Self::Gpu,
            Acceleration::Cuda => Self::Cuda,
            Acceleration::Cpu => Self::Cpu,
        }
    }
}

impl From<AccelerationDto> for Acceleration {
    fn from(acceleration: AccelerationDto) -> Self {
        match acceleration {
            AccelerationDto::Auto => Self::Auto,
            AccelerationDto::Gpu => Self::Gpu,
            AccelerationDto::Cuda => Self::Cuda,
            AccelerationDto::Cpu => Self::Cpu,
        }
    }
}

impl From<SkipKind> for SkipKindDto {
    fn from(kind: SkipKind) -> Self {
        match kind {
            SkipKind::Code => Self::Code,
            SkipKind::Formula => Self::Formula,
            SkipKind::Bibliography => Self::Bibliography,
            SkipKind::Urls => Self::Urls,
        }
    }
}

impl From<SkipKindDto> for SkipKind {
    fn from(kind: SkipKindDto) -> Self {
        match kind {
            SkipKindDto::Code => Self::Code,
            SkipKindDto::Formula => Self::Formula,
            SkipKindDto::Bibliography => Self::Bibliography,
            SkipKindDto::Urls => Self::Urls,
        }
    }
}

impl From<&Config> for AdvancedSettingsDto {
    fn from(config: &Config) -> Self {
        Self {
            source_lang: match &config.language.source {
                SourceLanguage::Auto => None,
                SourceLanguage::Fixed(code) => Some(code.as_str().to_owned()),
            },
            acceleration: config.runtime.acceleration.into(),
            gpu_layers: config.runtime.gpu_layers,
            context_size: config.runtime.context_size,
            threads: config.runtime.threads,
            temperature: config.runtime.temperature,
            unload_after_min: config.runtime.unload_after_min,
            look_ahead: config.translation.look_ahead,
            context_paragraphs: config.translation.context_paragraphs,
            skip: config
                .translation
                .skip
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
            instructions: config.translation.instructions.clone(),
            reader_request: config.translation.reader_request.clone(),
            ocr_dpi: config.ocr.dpi,
            ocr_engine: config.ocr.engine.into(),
            ocr_flag_below: config.ocr.flag_below.into(),
            image_cache: config.storage.image_cache.into(),
            developer_mode: config.advanced.developer_mode,
            allow_lan: config.privacy.allow_lan,
        }
    }
}

impl AdvancedSettingsDto {
    pub fn applied_to(&self, config: &Config) -> Result<Config, ErrorCode> {
        let source = match self.source_lang.as_deref() {
            None => SourceLanguage::Auto,
            Some(code) => SourceLanguage::Fixed(
                LanguageCode::parse(code).map_err(|_| ErrorCode::InvalidLanguage)?,
            ),
        };
        let instructions = self
            .instructions
            .clone()
            .filter(|text| !text.trim().is_empty());
        if let Some(text) = &instructions {
            validate_instructions(text).map_err(|_| ErrorCode::InvalidConfig)?;
        }
        let mut next = config.clone();
        next.language.source = source;
        next.runtime.acceleration = self.acceleration.into();
        next.runtime.gpu_layers = self.gpu_layers;
        next.runtime.context_size = self.context_size;
        next.runtime.threads = self.threads;
        next.runtime.temperature = self.temperature;
        next.runtime.unload_after_min = self.unload_after_min;
        next.translation.look_ahead = self.look_ahead;
        next.translation.context_paragraphs = self.context_paragraphs;
        next.translation.skip = self.skip.iter().copied().map(Into::into).collect();
        next.translation.instructions = instructions;
        next.translation.reader_request = self
            .reader_request
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        next.ocr.dpi = self.ocr_dpi;
        next.ocr.engine = self.ocr_engine.into();
        next.ocr.flag_below = self.ocr_flag_below.into();
        next.storage.image_cache = self.image_cache.into();
        next.advanced.developer_mode = self.developer_mode;
        next.privacy.allow_lan = self.allow_lan;
        if next.is_valid() {
            Ok(next)
        } else {
            Err(ErrorCode::InvalidConfig)
        }
    }
}

#[cfg(test)]
mod tests {
    use iris_config::{
        Config, ImageCacheLimit, OcrEngineChoice, OcrFlagBelow, SkipKind, SourceLanguage,
    };

    use super::{
        AccelerationDto, AdvancedSettingsDto, ImageCacheLimitDto, OcrEngineDto, OcrFlagBelowDto,
        SkipKindDto,
    };
    use crate::error::ErrorCode;

    fn settings() -> AdvancedSettingsDto {
        AdvancedSettingsDto::from(&Config::default())
    }

    #[test]
    fn defaults_round_trip_unchanged() {
        let config = Config::default();
        assert_eq!(settings().applied_to(&config), Ok(config));
    }

    #[test]
    fn every_field_reaches_the_config() {
        let dto = AdvancedSettingsDto {
            source_lang: Some("en".to_owned()),
            acceleration: AccelerationDto::Cpu,
            gpu_layers: Some(20),
            context_size: Some(8192),
            threads: Some(8),
            temperature: Some(0.2),
            unload_after_min: Some(10),
            look_ahead: 3,
            context_paragraphs: 2,
            skip: vec![SkipKindDto::Formula],
            instructions: Some("{glossary} {context}".to_owned()),
            reader_request: Some("Use a formal register.".to_owned()),
            ocr_dpi: 400,
            ocr_engine: OcrEngineDto::Tesseract,
            ocr_flag_below: OcrFlagBelowDto::Below85,
            image_cache: ImageCacheLimitDto::Unlimited,
            developer_mode: true,
            allow_lan: true,
        };
        let config = dto.applied_to(&Config::default()).unwrap();
        assert_eq!(
            config.language.source,
            SourceLanguage::Fixed(iris_domain::language::LanguageCode::parse("en").unwrap())
        );
        assert_eq!(config.translation.skip, vec![SkipKind::Formula]);
        assert_eq!(config.ocr.dpi, 400);
        assert_eq!(config.ocr.engine, OcrEngineChoice::Tesseract);
        assert_eq!(config.ocr.flag_below, OcrFlagBelow::Below85);
        assert_eq!(config.storage.image_cache, ImageCacheLimit::Unlimited);
        assert!(config.privacy.allow_lan);
        assert_eq!(AdvancedSettingsDto::from(&config), dto);
    }

    #[test]
    fn a_blank_reader_request_is_cleared() {
        let dto = AdvancedSettingsDto {
            reader_request: Some("  ".to_owned()),
            ..settings()
        };
        assert_eq!(
            dto.applied_to(&Config::default())
                .unwrap()
                .translation
                .reader_request,
            None
        );
    }

    #[test]
    fn default_ocr_choices_are_ocrs_flagging_below_seventy_percent() {
        let dto = settings();
        assert_eq!(dto.ocr_engine, OcrEngineDto::Ocrs);
        assert_eq!(dto.ocr_flag_below, OcrFlagBelowDto::Below70);
    }

    #[test]
    fn blank_instructions_restore_the_default_prompt() {
        let dto = AdvancedSettingsDto {
            instructions: Some("   ".to_owned()),
            ..settings()
        };
        assert_eq!(
            dto.applied_to(&Config::default())
                .unwrap()
                .translation
                .instructions,
            None
        );
    }

    #[test]
    fn instructions_without_placeholders_are_refused() {
        let dto = AdvancedSettingsDto {
            instructions: Some("Translate well.".to_owned()),
            ..settings()
        };
        assert_eq!(
            dto.applied_to(&Config::default()),
            Err(ErrorCode::InvalidConfig)
        );
    }

    #[test]
    fn out_of_range_values_and_bad_languages_are_refused() {
        let dpi = AdvancedSettingsDto {
            ocr_dpi: 123,
            ..settings()
        };
        assert_eq!(
            dpi.applied_to(&Config::default()),
            Err(ErrorCode::InvalidConfig)
        );
        let language = AdvancedSettingsDto {
            source_lang: Some("english".to_owned()),
            ..settings()
        };
        assert_eq!(
            language.applied_to(&Config::default()),
            Err(ErrorCode::InvalidLanguage)
        );
    }
}
