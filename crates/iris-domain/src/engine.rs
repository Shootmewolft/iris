use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EngineIdError {
    #[error("engine id is blank")]
    Blank,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EngineId(String);

impl EngineId {
    pub fn new(raw: &str) -> Result<Self, EngineIdError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(EngineIdError::Blank)
        } else {
            Ok(Self(trimmed.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Tier {
    Basic,
    Medium,
    High,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngineKind {
    External,
    Sidecar,
    Basic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineDescriptor {
    pub id: EngineId,
    pub kind: EngineKind,
    pub tier: Option<Tier>,
}

impl EngineDescriptor {
    pub fn new(id: EngineId, kind: EngineKind, tier: Option<Tier>) -> Self {
        Self { id, kind, tier }
    }
}

const FALLBACK_ORDER: [EngineKind; 2] = [EngineKind::Sidecar, EngineKind::Basic];

pub fn next_fallback(failed: &EngineId, available: &[EngineDescriptor]) -> Option<EngineId> {
    let failed_rank = available
        .iter()
        .find(|engine| &engine.id == failed)
        .and_then(|engine| FALLBACK_ORDER.iter().position(|kind| *kind == engine.kind));
    FALLBACK_ORDER
        .iter()
        .enumerate()
        .filter(|(rank, _)| failed_rank.is_none_or(|failed_rank| *rank > failed_rank))
        .find_map(|(_, kind)| {
            available
                .iter()
                .find(|engine| engine.kind == *kind && &engine.id != failed)
                .map(|engine| engine.id.clone())
        })
}
