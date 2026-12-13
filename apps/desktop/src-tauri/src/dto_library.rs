use iris_domain::library::ImportStage;
use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ImportStageDto {
    Opened { sections: u32 },
    Reading { section: u32, sample: u32 },
    Scanned { scanned: u32, sample: u32 },
}

impl From<ImportStage> for ImportStageDto {
    fn from(stage: ImportStage) -> Self {
        match stage {
            ImportStage::Opened { sections } => Self::Opened { sections },
            ImportStage::Reading { section, sample } => Self::Reading { section, sample },
            ImportStage::Scanned { scanned, sample } => Self::Scanned { scanned, sample },
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHealthDto {
    pub document_id: i64,
    pub scanned_pages: Vec<u32>,
    pub damaged_pages: Vec<u32>,
}

impl From<&iris_app::DocumentHealth> for DocumentHealthDto {
    fn from(health: &iris_app::DocumentHealth) -> Self {
        Self {
            document_id: health.document_id.0,
            scanned_pages: health.scanned.clone(),
            damaged_pages: health.damaged.clone(),
        }
    }
}
