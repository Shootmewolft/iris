use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use iris_domain::engine::EngineDescriptor;
use iris_domain::ports::{Clock, EngineError, TranslateRequest, TranslationEngine};
use iris_domain::translation::PromptVersion;
use tokio::sync::RwLock;

#[async_trait]
pub trait Launcher: Send + Sync {
    type Running: Send + Sync;

    async fn launch(&self) -> Result<Self::Running, EngineError>;
    fn engine<'a>(&self, running: &'a Self::Running) -> &'a dyn TranslationEngine;
    fn is_alive(&self, running: &mut Self::Running) -> bool;
    async fn stop(&self, running: Self::Running);
}

pub struct OnDemandEngine<L: Launcher> {
    launcher: L,
    descriptor: EngineDescriptor,
    prompt_version: PromptVersion,
    idle_after: Option<Duration>,
    clock: Arc<dyn Clock>,
    last_used: AtomicI64,
    retired: AtomicBool,
    running: RwLock<Option<L::Running>>,
}

impl<L: Launcher> OnDemandEngine<L> {
    pub fn new(
        launcher: L,
        descriptor: EngineDescriptor,
        prompt_version: PromptVersion,
        idle_after: Option<Duration>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let last_used = AtomicI64::new(clock.now().0);
        Self {
            launcher,
            descriptor,
            prompt_version,
            idle_after,
            clock,
            last_used,
            retired: AtomicBool::new(false),
            running: RwLock::new(None),
        }
    }

    #[must_use]
    pub fn with_running(self, running: L::Running) -> Self {
        Self {
            running: RwLock::new(Some(running)),
            ..self
        }
    }

    pub fn launcher(&self) -> &L {
        &self.launcher
    }

    pub async fn is_loaded(&self) -> bool {
        self.running.read().await.is_some()
    }

    pub async fn ensure_loaded(&self) -> Result<(), EngineError> {
        let mut running = self.running.write().await;
        if self.retired.load(Ordering::SeqCst) {
            return Err(EngineError::Unavailable);
        }
        if running.is_none() {
            *running = Some(self.launcher.launch().await?);
            self.touch();
        }
        Ok(())
    }

    pub async fn release_if_unused(&self) -> bool {
        let Ok(mut running) = self.running.try_write() else {
            return false;
        };
        let Some(current) = running.as_mut() else {
            return false;
        };
        let crashed = !self.launcher.is_alive(current);
        if !crashed && !self.is_idle() {
            return false;
        }
        if let Some(stopped) = running.take() {
            self.launcher.stop(stopped).await;
        }
        true
    }

    pub async fn shutdown(&self) {
        let mut running = self.running.write().await;
        self.retired.store(true, Ordering::SeqCst);
        if let Some(stopped) = running.take() {
            self.launcher.stop(stopped).await;
        }
    }

    fn touch(&self) {
        self.last_used.store(self.clock.now().0, Ordering::SeqCst);
    }

    fn is_idle(&self) -> bool {
        self.idle_after.is_some_and(|window| {
            let idle_seconds = self.clock.now().0 - self.last_used.load(Ordering::SeqCst);
            u64::try_from(idle_seconds).is_ok_and(|seconds| seconds >= window.as_secs())
        })
    }
}

#[async_trait]
impl<L: Launcher> TranslationEngine for OnDemandEngine<L> {
    fn descriptor(&self) -> &EngineDescriptor {
        &self.descriptor
    }

    fn prompt_version(&self) -> PromptVersion {
        self.prompt_version
    }

    async fn is_available(&self) -> bool {
        match self.running.read().await.as_ref() {
            Some(running) => self.launcher.engine(running).is_available().await,
            None => true,
        }
    }

    async fn translate(&self, request: &TranslateRequest) -> Result<String, EngineError> {
        loop {
            {
                let running = self.running.read().await;
                if let Some(current) = running.as_ref() {
                    self.touch();
                    let result = self.launcher.engine(current).translate(request).await;
                    self.touch();
                    return result;
                }
            }
            self.ensure_loaded().await?;
        }
    }
}
