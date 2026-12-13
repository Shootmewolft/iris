mod preserve;
pub mod relocation;
mod runtime;

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use iris_domain::language::LanguageCode;
use iris_domain::queue::DEFAULT_LOOK_AHEAD;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use runtime::{
    Acceleration, LaunchParams, MAX_CONTEXT_SIZE, MAX_GPU_LAYERS, MAX_TEMPERATURE, MAX_THREADS,
    MAX_UNLOAD_AFTER_MIN, MIN_CONTEXT_SIZE, MIN_TEMPERATURE, MIN_THREADS, MIN_UNLOAD_AFTER_MIN,
    RuntimeSettings,
};

const DEFAULT_TARGET: &str = "es";
const DEFAULT_SOURCE: &str = "en";
const DEFAULT_CONTEXT_SIZE: u32 = 4096;
const ONBOARDING_DONE_KEY: &str = "onboarding_done";
const AUTO_SOURCE: &str = "auto";
const DEFAULT_CONTEXT_PARAGRAPHS: u32 = 1;
pub const MAX_CONTEXT_PARAGRAPHS: u32 = 5;
pub const MAX_LOOK_AHEAD: u32 = 20;
pub const OCR_DPI_CHOICES: [u32; 3] = [200, 300, 400];
const DEFAULT_OCR_DPI: u32 = 300;
const OCR_FLAG_BELOW_70_FRACTION: f32 = iris_domain::ocr::DEFAULT_OCR_FLAG_BELOW;
const OCR_FLAG_BELOW_85_FRACTION: f32 = 0.85;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("config file could not be read")]
    Unreadable,
    #[error("config file is invalid at line {line:?}")]
    Invalid { line: Option<usize> },
    #[error("config file could not be written")]
    Unwritable,
    #[error("a setting is out of its allowed range")]
    OutOfRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineOrigin {
    Sidecar,
    LmStudio,
    Ollama,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptStyle {
    HyMt,
    Generic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineConfig {
    pub origin: EngineOrigin,
    pub base_url: Option<String>,
    pub model: String,
    pub gguf_path: Option<PathBuf>,
    pub prompt_style: PromptStyle,
    pub gpu_layers: u32,
    pub context_size: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum SourceLanguage {
    #[default]
    Auto,
    Fixed(LanguageCode),
}

impl TryFrom<String> for SourceLanguage {
    type Error = iris_domain::language::LanguageError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        if raw.trim() == AUTO_SOURCE {
            Ok(Self::Auto)
        } else {
            LanguageCode::parse(&raw).map(Self::Fixed)
        }
    }
}

impl From<SourceLanguage> for String {
    fn from(source: SourceLanguage) -> Self {
        match source {
            SourceLanguage::Auto => AUTO_SOURCE.to_owned(),
            SourceLanguage::Fixed(code) => code.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanguageSettings {
    pub target: LanguageCode,
    pub fallback_source: LanguageCode,
    pub ui: Option<LanguageCode>,
    pub source: SourceLanguage,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeSetting {
    #[default]
    System,
    Light,
    Sepia,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub theme: ThemeSetting,
    pub text_size: TextSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipKind {
    Code,
    Formula,
    Bibliography,
    Urls,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TranslationSettings {
    pub look_ahead: u32,
    pub context_paragraphs: u32,
    pub skip: Vec<SkipKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reader_request: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StorageSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models_dir: Option<PathBuf>,
    pub image_cache: ImageCacheLimit,
}

const TWO_GIGABYTES: u64 = 2_000_000_000;
const FIVE_GIGABYTES: u64 = 5_000_000_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageCacheLimit {
    TwoGb,
    #[default]
    FiveGb,
    Unlimited,
}

impl ImageCacheLimit {
    pub fn bytes(self) -> Option<u64> {
        match self {
            Self::TwoGb => Some(TWO_GIGABYTES),
            Self::FiveGb => Some(FIVE_GIGABYTES),
            Self::Unlimited => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OcrEngineChoice {
    #[default]
    Ocrs,
    Tesseract,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OcrFlagBelow {
    #[default]
    Below70,
    Below85,
}

impl OcrFlagBelow {
    pub fn fraction(self) -> f32 {
        match self {
            Self::Below70 => OCR_FLAG_BELOW_70_FRACTION,
            Self::Below85 => OCR_FLAG_BELOW_85_FRACTION,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OcrSettings {
    pub dpi: u32,
    pub engine: OcrEngineChoice,
    pub flag_below: OcrFlagBelow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrivacySettings {
    pub allow_lan: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdvancedSettings {
    pub developer_mode: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelSettings {
    pub preferred: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub onboarding_done: bool,
    pub language: LanguageSettings,
    pub translation: TranslationSettings,
    pub appearance: AppearanceSettings,
    pub privacy: PrivacySettings,
    pub advanced: AdvancedSettings,
    pub models: ModelSettings,
    pub storage: StorageSettings,
    pub runtime: RuntimeSettings,
    pub ocr: OcrSettings,
    pub engine: Option<EngineConfig>,
}

impl Default for LanguageSettings {
    fn default() -> Self {
        Self {
            target: builtin_language(DEFAULT_TARGET),
            fallback_source: builtin_language(DEFAULT_SOURCE),
            ui: None,
            source: SourceLanguage::Auto,
        }
    }
}

impl Default for TranslationSettings {
    fn default() -> Self {
        Self {
            look_ahead: DEFAULT_LOOK_AHEAD,
            context_paragraphs: DEFAULT_CONTEXT_PARAGRAPHS,
            skip: vec![
                SkipKind::Code,
                SkipKind::Formula,
                SkipKind::Urls,
                SkipKind::Bibliography,
            ],
            instructions: None,
            reader_request: None,
        }
    }
}

impl StorageSettings {
    pub fn database_or(&self, default: &Path, home: Option<&Path>) -> PathBuf {
        located(self.database.as_deref(), default, home)
    }

    pub fn models_dir_or(&self, default: &Path, home: Option<&Path>) -> PathBuf {
        located(self.models_dir.as_deref(), default, home)
    }
}

fn located(configured: Option<&Path>, default: &Path, home: Option<&Path>) -> PathBuf {
    match (configured, home) {
        (Some(path), Some(home)) => resolve_user_path(&path.to_string_lossy(), home),
        (Some(path), None) => path.to_path_buf(),
        (None, _) => default.to_path_buf(),
    }
}

impl Default for OcrSettings {
    fn default() -> Self {
        Self {
            dpi: DEFAULT_OCR_DPI,
            engine: OcrEngineChoice::default(),
            flag_below: OcrFlagBelow::default(),
        }
    }
}

impl Config {
    pub fn is_valid(&self) -> bool {
        self.runtime.is_valid()
            && OCR_DPI_CHOICES.contains(&self.ocr.dpi)
            && self.translation.context_paragraphs <= MAX_CONTEXT_PARAGRAPHS
            && self.translation.look_ahead <= MAX_LOOK_AHEAD
    }
}

impl EngineConfig {
    pub const DEFAULT_CONTEXT_SIZE: u32 = DEFAULT_CONTEXT_SIZE;
}

fn builtin_language(code: &str) -> LanguageCode {
    LanguageCode::parse(code).unwrap_or_else(|_| unreachable!())
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConfigChanges {
    pub engine: bool,
    pub runtime: bool,
    pub language: bool,
    pub translation: bool,
    pub ocr: bool,
    pub interface: bool,
}

impl ConfigChanges {
    pub fn between(old: &Config, new: &Config) -> Self {
        let language = old.language != new.language;
        Self {
            engine: old.engine != new.engine
                || old.models != new.models
                || old.privacy != new.privacy
                || old.language.target != new.language.target,
            runtime: old.runtime != new.runtime
                || old.translation.instructions != new.translation.instructions
                || old.translation.reader_request != new.translation.reader_request,
            language,
            translation: old.translation.look_ahead != new.translation.look_ahead
                || old.translation.context_paragraphs != new.translation.context_paragraphs
                || old.translation.skip != new.translation.skip,
            ocr: old.ocr != new.ocr,
            interface: language
                || old.appearance != new.appearance
                || old.advanced != new.advanced
                || old.onboarding_done != new.onboarding_done,
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

pub fn load(path: &Path) -> Result<Config, ConfigError> {
    match fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Config::default()),
        Err(_) => Err(ConfigError::Unreadable),
    }
}

fn parse(text: &str) -> Result<Config, ConfigError> {
    let invalid = |error: toml::de::Error| ConfigError::Invalid {
        line: line_of(text, error.span().map(|span| span.start)),
    };
    let mut config: Config = toml::from_str(text).map_err(invalid)?;
    let table: toml::Table = toml::from_str(text).map_err(invalid)?;
    if !table.contains_key(ONBOARDING_DONE_KEY) {
        config.onboarding_done = config.engine.is_some();
    }
    Ok(config)
}

pub fn save(path: &Path, config: &Config) -> Result<(), ConfigError> {
    if !config.is_valid() {
        return Err(ConfigError::OutOfRange);
    }
    let fresh = toml::to_string_pretty(config).map_err(|_| ConfigError::Unwritable)?;
    let text = fs::read_to_string(path)
        .ok()
        .and_then(|existing| preserve::merge_into_existing(&existing, &fresh))
        .unwrap_or(fresh);
    let directory = path.parent().ok_or(ConfigError::Unwritable)?;
    fs::create_dir_all(directory).map_err(|_| ConfigError::Unwritable)?;
    let mut file =
        tempfile::NamedTempFile::new_in(directory).map_err(|_| ConfigError::Unwritable)?;
    file.write_all(text.as_bytes())
        .map_err(|_| ConfigError::Unwritable)?;
    file.persist(path).map_err(|_| ConfigError::Unwritable)?;
    Ok(())
}

fn line_of(text: &str, offset: Option<usize>) -> Option<usize> {
    offset.map(|offset| text[..offset.min(text.len())].lines().count().max(1))
}

const HOME_MARKER: &str = "~";

pub fn resolve_user_path(raw: &str, home: &Path) -> PathBuf {
    let trimmed = raw.trim();
    let relative = Path::new(trimmed);
    match relative.strip_prefix(HOME_MARKER) {
        Ok(rest)
            if relative
                .components()
                .next()
                .is_some_and(|first| first.as_os_str() == HOME_MARKER) =>
        {
            home.join(rest)
        }
        _ => PathBuf::from(trimmed),
    }
}
