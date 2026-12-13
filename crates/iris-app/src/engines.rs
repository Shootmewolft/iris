use std::collections::BTreeMap;
use std::sync::Arc;

use iris_domain::engine::{EngineDescriptor, EngineId, EngineKind};
use iris_domain::ports::TranslationEngine;
use iris_domain::translation::PromptVersion;

#[derive(Clone, Default)]
pub(crate) struct EngineSet {
    engines: Vec<Arc<dyn TranslationEngine>>,
    active: Option<EngineId>,
}

impl EngineSet {
    pub(crate) fn new(engines: Vec<Arc<dyn TranslationEngine>>, active: EngineId) -> Self {
        let active = engines
            .iter()
            .any(|engine| engine.descriptor().id == active)
            .then_some(active);
        Self { engines, active }
    }

    pub(crate) fn active_id(&self) -> Option<EngineId> {
        self.active.clone()
    }

    pub(crate) fn active(&self) -> Option<Arc<dyn TranslationEngine>> {
        self.active.as_ref().and_then(|id| self.get(id))
    }

    pub(crate) fn get(&self, id: &EngineId) -> Option<Arc<dyn TranslationEngine>> {
        self.engines
            .iter()
            .find(|engine| &engine.descriptor().id == id)
            .cloned()
    }

    pub(crate) fn basic_id(&self) -> Option<EngineId> {
        self.engines
            .iter()
            .map(|engine| engine.descriptor())
            .find(|descriptor| descriptor.kind == EngineKind::Basic)
            .map(|descriptor| descriptor.id.clone())
    }

    pub(crate) fn descriptors(&self) -> Vec<EngineDescriptor> {
        self.engines
            .iter()
            .map(|engine| engine.descriptor().clone())
            .collect()
    }

    pub(crate) fn prompt_versions(&self) -> BTreeMap<EngineId, PromptVersion> {
        self.engines
            .iter()
            .map(|engine| (engine.descriptor().id.clone(), engine.prompt_version()))
            .collect()
    }
}
