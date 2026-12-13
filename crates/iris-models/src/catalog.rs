use std::collections::HashSet;

use iris_domain::engine::Tier;
use iris_domain::language::LanguagePair;
use serde::Deserialize;
use thiserror::Error;

use crate::download::DownloadOrigin;

const EMBEDDED_CATALOG: &str = include_str!("../catalog/models.toml");
const SHA256_HEX_LEN: usize = 64;
const REVISION_HEX_LEN: usize = 40;
const REPO_SEPARATOR: char = '/';
const HIDDEN_PREFIX: char = '.';
const ALLOWED_NAME_PUNCTUATION: [char; 3] = ['-', '_', '.'];
const RESOLVE_SEGMENT: &str = "resolve";

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum CatalogError {
    #[error("catalog is not valid toml")]
    Malformed,
    #[error("model id is not a safe path segment")]
    InvalidModelId,
    #[error("model id appears more than once")]
    DuplicateModelId,
    #[error("repository is not owner/name")]
    InvalidRepo,
    #[error("revision is not a commit hash")]
    InvalidRevision,
    #[error("model has no files")]
    NoFiles,
    #[error("file name is not a safe path segment")]
    InvalidFileName,
    #[error("file has zero size")]
    EmptyFile,
    #[error("sha256 is not 64 hex characters")]
    InvalidSha256,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelEngine {
    Gguf,
    OpusMt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelRole {
    Primary,
    Alternative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum License {
    #[serde(rename = "Apache-2.0")]
    Apache2,
    #[serde(rename = "MIT")]
    Mit,
    #[serde(rename = "CC-BY-4.0")]
    CcBy4,
}

impl License {
    pub fn requires_attribution(self) -> bool {
        matches!(self, Self::CcBy4)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "coverage", rename_all = "snake_case")]
pub enum LanguageCoverage {
    Multilingual,
    Pairs { pairs: Vec<LanguagePair> },
}

impl LanguageCoverage {
    pub fn supports(&self, pair: &LanguagePair) -> bool {
        match self {
            Self::Multilingual => true,
            Self::Pairs { pairs } => pairs.contains(pair),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub struct ModelId(String);

impl ModelId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ModelFile {
    name: String,
    size_bytes: u64,
    sha256: String,
}

impl ModelFile {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    fn validate(&self) -> Result<(), CatalogError> {
        if !is_safe_segment(&self.name) {
            return Err(CatalogError::InvalidFileName);
        }
        if self.size_bytes == 0 {
            return Err(CatalogError::EmptyFile);
        }
        if !is_lower_hex(&self.sha256, SHA256_HEX_LEN) {
            return Err(CatalogError::InvalidSha256);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CatalogModel {
    id: ModelId,
    display_name: String,
    tier: Tier,
    role: ModelRole,
    engine: ModelEngine,
    license: License,
    repo: String,
    revision: String,
    languages: LanguageCoverage,
    files: Vec<ModelFile>,
}

impl CatalogModel {
    pub fn id(&self) -> &ModelId {
        &self.id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn tier(&self) -> Tier {
        self.tier
    }

    pub fn role(&self) -> ModelRole {
        self.role
    }

    pub fn engine(&self) -> ModelEngine {
        self.engine
    }

    pub fn license(&self) -> License {
        self.license
    }

    pub fn attribution_required(&self) -> bool {
        self.license.requires_attribution()
    }

    pub fn repo(&self) -> &str {
        &self.repo
    }

    pub fn revision(&self) -> &str {
        &self.revision
    }

    pub fn languages(&self) -> &LanguageCoverage {
        &self.languages
    }

    pub fn supports(&self, pair: &LanguagePair) -> bool {
        self.languages.supports(pair)
    }

    pub fn files(&self) -> &[ModelFile] {
        &self.files
    }

    pub fn total_size_bytes(&self) -> u64 {
        self.files.iter().map(ModelFile::size_bytes).sum()
    }

    pub fn file_url(&self, origin: &DownloadOrigin, file: &ModelFile) -> String {
        format!(
            "{}/{}/{RESOLVE_SEGMENT}/{}/{}",
            origin.as_str(),
            self.repo,
            self.revision,
            file.name
        )
    }

    fn validate(&self) -> Result<(), CatalogError> {
        if !is_safe_segment(self.id.as_str()) {
            return Err(CatalogError::InvalidModelId);
        }
        if !is_valid_repo(&self.repo) {
            return Err(CatalogError::InvalidRepo);
        }
        if !is_lower_hex(&self.revision, REVISION_HEX_LEN) {
            return Err(CatalogError::InvalidRevision);
        }
        if self.files.is_empty() {
            return Err(CatalogError::NoFiles);
        }
        self.files.iter().try_for_each(ModelFile::validate)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Catalog {
    models: Vec<CatalogModel>,
}

impl Catalog {
    pub fn embedded() -> Result<Self, CatalogError> {
        Self::parse(EMBEDDED_CATALOG)
    }

    pub fn parse(raw: &str) -> Result<Self, CatalogError> {
        let catalog: Self = toml::from_str(raw).map_err(|_| CatalogError::Malformed)?;
        let mut seen = HashSet::new();
        for model in &catalog.models {
            model.validate()?;
            if !seen.insert(model.id.clone()) {
                return Err(CatalogError::DuplicateModelId);
            }
        }
        Ok(catalog)
    }

    pub fn models(&self) -> &[CatalogModel] {
        &self.models
    }

    pub fn find(&self, id: &ModelId) -> Option<&CatalogModel> {
        self.models.iter().find(|model| &model.id == id)
    }
}

fn is_safe_segment(raw: &str) -> bool {
    !raw.is_empty()
        && !raw.starts_with(HIDDEN_PREFIX)
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ALLOWED_NAME_PUNCTUATION.contains(&c))
}

fn is_valid_repo(raw: &str) -> bool {
    match raw.split_once(REPO_SEPARATOR) {
        Some((owner, name)) => is_safe_segment(owner) && is_safe_segment(name),
        None => false,
    }
}

fn is_lower_hex(raw: &str, len: usize) -> bool {
    raw.len() == len
        && raw
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}
