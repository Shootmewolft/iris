use iris_domain::book::{ExportOptions, ExportRange, MissingTranslation};
use serde::Deserialize;
use specta::Type;

use crate::dto::{ExportFormatDto, ExportLayoutDto};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ExportRangeDto {
    WholeBook,
    Sections { first: u32, last: u32 },
}

impl From<ExportRangeDto> for ExportRange {
    fn from(range: ExportRangeDto) -> Self {
        match range {
            ExportRangeDto::WholeBook => Self::WholeBook,
            ExportRangeDto::Sections { first, last } => Self::Sections { first, last },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MissingTranslationDto {
    KeepOriginalMarked,
    Omit,
}

impl From<MissingTranslationDto> for MissingTranslation {
    fn from(missing: MissingTranslationDto) -> Self {
        match missing {
            MissingTranslationDto::KeepOriginalMarked => Self::KeepOriginalMarked,
            MissingTranslationDto::Omit => Self::Omit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportOptionsDto {
    pub format: ExportFormatDto,
    pub layout: ExportLayoutDto,
    pub range: ExportRangeDto,
    pub include_notes: bool,
    pub missing: MissingTranslationDto,
}

impl From<ExportOptionsDto> for ExportOptions {
    fn from(options: ExportOptionsDto) -> Self {
        Self {
            format: options.format.into(),
            layout: options.layout.into(),
            range: options.range.into(),
            include_notes: options.include_notes,
            missing: options.missing.into(),
        }
    }
}
