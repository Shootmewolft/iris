#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use iris_domain::engine::{EngineDescriptor, EngineId, EngineKind};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::ports::{Clock, EngineError, RequestKind, TranslateRequest, TranslationEngine};
use iris_domain::translation::{PromptVersion, Timestamp};
use iris_engines::on_demand::{Launcher, OnDemandEngine};
use tokio::sync::Notify;

const IDLE: Duration = Duration::from_secs(600);
const TRANSLATION: &str = "Hola.";

struct FakeClock(AtomicI64);

impl FakeClock {
    fn advance(&self, by: Duration) {
        self.0
            .fetch_add(i64::try_from(by.as_secs()).unwrap(), Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        Timestamp(self.0.load(Ordering::SeqCst))
    }
}

struct FakeRunning {
    engine: FakeEngine,
    alive: Arc<AtomicBool>,
}

struct FakeEngine {
    descriptor: EngineDescriptor,
    gate: Option<Arc<Notify>>,
}

#[async_trait]
impl TranslationEngine for FakeEngine {
    fn descriptor(&self) -> &EngineDescriptor {
        &self.descriptor
    }

    fn prompt_version(&self) -> PromptVersion {
        PromptVersion(1)
    }

    async fn is_available(&self) -> bool {
        true
    }

    async fn translate(&self, _request: &TranslateRequest) -> Result<String, EngineError> {
        if let Some(gate) = &self.gate {
            gate.notified().await;
        }
        Ok(TRANSLATION.to_owned())
    }
}

#[derive(Default)]
struct FakeLauncher {
    launched: AtomicUsize,
    stopped: AtomicUsize,
    fail: AtomicBool,
    gate: Option<Arc<Notify>>,
    alive: Arc<AtomicBool>,
}

#[async_trait]
impl Launcher for FakeLauncher {
    type Running = FakeRunning;

    async fn launch(&self) -> Result<FakeRunning, EngineError> {
        if self.fail.load(Ordering::SeqCst) {
            return Err(EngineError::Unavailable);
        }
        self.launched.fetch_add(1, Ordering::SeqCst);
        self.alive.store(true, Ordering::SeqCst);
        Ok(FakeRunning {
            engine: FakeEngine {
                descriptor: descriptor(),
                gate: self.gate.clone(),
            },
            alive: self.alive.clone(),
        })
    }

    fn engine<'a>(&self, running: &'a FakeRunning) -> &'a dyn TranslationEngine {
        &running.engine
    }

    fn is_alive(&self, running: &mut FakeRunning) -> bool {
        running.alive.load(Ordering::SeqCst)
    }

    async fn stop(&self, _running: FakeRunning) {
        self.stopped.fetch_add(1, Ordering::SeqCst);
    }
}

fn descriptor() -> EngineDescriptor {
    EngineDescriptor::new(
        EngineId::new("iris:fake").unwrap(),
        EngineKind::Sidecar,
        None,
    )
}

fn request() -> TranslateRequest {
    TranslateRequest {
        text: "Hello.".to_owned(),
        pair: LanguagePair::new(
            LanguageCode::parse("en").unwrap(),
            LanguageCode::parse("es").unwrap(),
        ),
        context: None,
        glossary: Vec::new(),
        kind: RequestKind::Paragraph,
        instruction: None,
    }
}

fn engine(
    launcher: FakeLauncher,
    idle: Option<Duration>,
) -> (Arc<OnDemandEngine<FakeLauncher>>, Arc<FakeClock>) {
    let clock = Arc::new(FakeClock(AtomicI64::new(0)));
    let engine = OnDemandEngine::new(
        launcher,
        descriptor(),
        PromptVersion(7),
        idle,
        clock.clone(),
    );
    (Arc::new(engine), clock)
}

#[tokio::test]
async fn the_model_loads_on_the_first_request_and_stays_loaded() {
    let (engine, _clock) = engine(FakeLauncher::default(), Some(IDLE));
    assert!(!engine.is_loaded().await);
    assert_eq!(engine.translate(&request()).await.unwrap(), TRANSLATION);
    assert_eq!(engine.translate(&request()).await.unwrap(), TRANSLATION);
    assert_eq!(engine.launcher().launched.load(Ordering::SeqCst), 1);
    assert!(engine.is_loaded().await);
    assert_eq!(engine.prompt_version(), PromptVersion(7));
    assert_eq!(engine.descriptor(), &descriptor());
}

#[tokio::test]
async fn an_idle_model_is_released_only_after_the_idle_window() {
    let (engine, clock) = engine(FakeLauncher::default(), Some(IDLE));
    engine.translate(&request()).await.unwrap();
    clock.advance(IDLE - Duration::from_secs(1));
    assert!(!engine.release_if_unused().await);
    clock.advance(Duration::from_secs(1));
    assert!(engine.release_if_unused().await);
    assert_eq!(engine.launcher().stopped.load(Ordering::SeqCst), 1);
    assert!(!engine.is_loaded().await);
}

#[tokio::test]
async fn a_released_model_reloads_on_the_next_request() {
    let (engine, clock) = engine(FakeLauncher::default(), Some(IDLE));
    engine.translate(&request()).await.unwrap();
    clock.advance(IDLE);
    engine.release_if_unused().await;
    assert_eq!(engine.translate(&request()).await.unwrap(), TRANSLATION);
    assert_eq!(engine.launcher().launched.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_model_is_never_released_during_a_request() {
    let gate = Arc::new(Notify::new());
    let launcher = FakeLauncher {
        gate: Some(gate.clone()),
        ..FakeLauncher::default()
    };
    let (engine, clock) = engine(launcher, Some(IDLE));
    let running = engine.clone();
    let pending = tokio::spawn(async move { running.translate(&request()).await });
    while !engine.is_loaded().await {
        tokio::task::yield_now().await;
    }
    tokio::task::yield_now().await;
    clock.advance(IDLE * 2);
    assert!(!engine.release_if_unused().await);
    gate.notify_one();
    assert_eq!(pending.await.unwrap().unwrap(), TRANSLATION);
    assert!(!engine.release_if_unused().await);
    assert_eq!(engine.launcher().stopped.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn without_an_idle_window_the_model_stays_loaded() {
    let (engine, clock) = engine(FakeLauncher::default(), None);
    engine.translate(&request()).await.unwrap();
    clock.advance(IDLE * 100);
    assert!(!engine.release_if_unused().await);
    assert!(engine.is_loaded().await);
}

#[tokio::test]
async fn a_crashed_model_is_released_and_reloaded_on_demand() {
    let (engine, _clock) = engine(FakeLauncher::default(), None);
    engine.translate(&request()).await.unwrap();
    engine.launcher().alive.store(false, Ordering::SeqCst);
    assert!(engine.release_if_unused().await);
    assert_eq!(engine.translate(&request()).await.unwrap(), TRANSLATION);
    assert_eq!(engine.launcher().launched.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_failed_launch_is_reported_and_retried_later() {
    let launcher = FakeLauncher::default();
    launcher.fail.store(true, Ordering::SeqCst);
    let (engine, _clock) = engine(launcher, Some(IDLE));
    assert_eq!(
        engine.translate(&request()).await,
        Err(EngineError::Unavailable)
    );
    assert!(!engine.is_loaded().await);
    engine.launcher().fail.store(false, Ordering::SeqCst);
    assert_eq!(engine.ensure_loaded().await, Ok(()));
    assert!(engine.is_loaded().await);
}

#[tokio::test]
async fn shutting_down_stops_a_loaded_model() {
    let (engine, _clock) = engine(FakeLauncher::default(), Some(IDLE));
    engine.ensure_loaded().await.unwrap();
    engine.shutdown().await;
    assert_eq!(engine.launcher().stopped.load(Ordering::SeqCst), 1);
    assert!(!engine.is_loaded().await);
    assert_eq!(
        engine.translate(&request()).await,
        Err(EngineError::Unavailable)
    );
    assert_eq!(engine.ensure_loaded().await, Err(EngineError::Unavailable));
    assert_eq!(engine.launcher().launched.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_preloaded_model_is_used_without_launching() {
    let launcher = FakeLauncher::default();
    let preloaded = launcher.launch().await.unwrap();
    let clock: Arc<dyn Clock> = Arc::new(FakeClock(AtomicI64::new(0)));
    let engine = OnDemandEngine::new(launcher, descriptor(), PromptVersion(1), Some(IDLE), clock)
        .with_running(preloaded);
    assert!(engine.is_loaded().await);
    assert_eq!(engine.translate(&request()).await.unwrap(), TRANSLATION);
    assert_eq!(engine.launcher().launched.load(Ordering::SeqCst), 1);
}
