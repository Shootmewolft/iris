pub mod background;
mod chapter;
mod engines;
mod error;
pub mod export;
pub mod models;
pub mod notes;
pub mod ocr;
mod queue;
pub mod search;
pub mod study;
mod view;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use iris_domain::document::{BlockKind, SkipPolicy};
use iris_domain::engine::{EngineId, next_fallback};
use iris_domain::events::{DomainEvent, FailureReason};
use iris_domain::glossary::{AppliedGlossary, Glossary};
use iris_domain::language::{LanguageCode, LanguagePair, detect};
use iris_domain::library::{
    Block, BlockId, DocumentId, DocumentInfo, DocumentPassword, DocumentRecord, ImportStage,
    NewDocument, RenderedPage, SectionCondition, SectionKind, clamp_render_width,
};
use iris_domain::ocr::{DEFAULT_OCR_FLAG_BELOW, page_fraction, whole_page_figure};
use iris_domain::ports::{
    BackgroundStatus, Clock, DocumentRepo, DocumentSource, EngineError, EventSink, GlossaryRepo,
    GlossaryScope, PageRenderer, RequestKind, SourceError, TranslateRequest, TranslationEngine,
    TranslationRepo,
};
use iris_domain::queue::{Priority, priority_for_section};
use iris_domain::table::{
    TableGrid, apply_cell_translations, apply_table_response, table_request_text,
    translatable_cells, translates_tables_cell_by_cell,
};
use iris_domain::translation::{
    Display, Expectation, StoredTranslation, UserEdit, is_plausible, select_display,
    select_provenance,
};
use tokio::sync::{Notify, RwLock};
use tokio::task::JoinHandle;

pub use error::AppError;
use view::Shown;
pub use view::{
    BlockRegion, BlockState, BlockView, DocumentHealth, DocumentOverview, OutlineHeading,
    SectionOverview, SectionProgress, SectionView,
};

use engines::EngineSet;
use queue::{QueueState, QueuedJob};

const LANGUAGE_SAMPLE_SECTIONS: u32 = 3;
const TRANSLATION_ATTEMPTS: usize = 2;
const DEFAULT_CONTEXT_PARAGRAPHS: u32 = 1;
const CONTEXT_SEPARATOR: &str = "\n\n";

pub struct Services {
    pub source: Arc<dyn DocumentSource>,
    pub renderer: Arc<dyn PageRenderer>,
    pub documents: Arc<dyn DocumentRepo>,
    pub translations: Arc<dyn TranslationRepo>,
    pub glossary: Arc<dyn GlossaryRepo>,
    pub events: Arc<dyn EventSink>,
    pub clock: Arc<dyn Clock>,
    pub notes: Arc<dyn iris_domain::ports::NoteRepo>,
    pub search: Arc<dyn iris_domain::ports::SearchIndex>,
    pub background: Arc<dyn iris_domain::ports::BackgroundRepo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderSettings {
    pub look_ahead: u32,
    pub recovery_interval: Duration,
    pub default_target: LanguageCode,
    pub fallback_source: LanguageCode,
}

pub struct Iris {
    inner: Arc<Inner>,
    worker: JoinHandle<()>,
}

struct Inner {
    services: Services,
    settings: ReaderSettings,
    engines: RwLock<EngineSet>,
    queue: Mutex<QueueState>,
    failures: Mutex<HashMap<BlockId, FailureReason>>,
    parked: Mutex<Vec<QueuedJob>>,
    passwords: Mutex<HashMap<DocumentId, DocumentPassword>>,
    default_target: Mutex<LanguageCode>,
    fixed_source: Mutex<Option<LanguageCode>>,
    context_paragraphs: AtomicU32,
    ocr_flag_below_bits: AtomicU32,
    skip_policy: Mutex<SkipPolicy>,
    wake: Notify,
    background: background::BackgroundState,
}

enum AttemptError {
    Engine(EngineError),
    Implausible,
}

impl Iris {
    pub fn start(services: Services, settings: ReaderSettings) -> Self {
        let default_target = Mutex::new(settings.default_target.clone());
        let inner = Arc::new(Inner {
            queue: Mutex::new(QueueState::new(settings.look_ahead)),
            services,
            settings,
            engines: RwLock::new(EngineSet::default()),
            failures: Mutex::new(HashMap::new()),
            parked: Mutex::new(Vec::new()),
            passwords: Mutex::new(HashMap::new()),
            default_target,
            fixed_source: Mutex::new(None),
            context_paragraphs: AtomicU32::new(DEFAULT_CONTEXT_PARAGRAPHS),
            ocr_flag_below_bits: AtomicU32::new(DEFAULT_OCR_FLAG_BELOW.to_bits()),
            skip_policy: Mutex::new(SkipPolicy::default()),
            wake: Notify::new(),
            background: background::BackgroundState::default(),
        });
        let worker = tokio::spawn(Inner::run(inner.clone()));
        Self { inner, worker }
    }

    pub async fn set_engines(&self, engines: Vec<Arc<dyn TranslationEngine>>, active: EngineId) {
        *self.inner.engines.write().await = EngineSet::new(engines, active);
        self.inner.wake.notify_one();
    }

    pub fn set_default_target(&self, target: LanguageCode) {
        *self.inner.lock_default_target() = target;
    }

    pub fn set_fixed_source(&self, source: Option<LanguageCode>) {
        *self
            .inner
            .fixed_source
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = source;
    }

    pub fn set_context_paragraphs(&self, paragraphs: u32) {
        self.inner
            .context_paragraphs
            .store(paragraphs, Ordering::Relaxed);
    }

    pub fn set_ocr_flag_below(&self, fraction: f32) {
        self.inner
            .ocr_flag_below_bits
            .store(fraction.to_bits(), Ordering::Relaxed);
    }

    pub fn set_skip_policy(&self, policy: SkipPolicy) {
        *self
            .inner
            .skip_policy
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = policy;
    }

    pub fn set_look_ahead(&self, look_ahead: u32) {
        self.inner.lock_queue().set_look_ahead(look_ahead);
    }

    pub async fn active_engine(&self) -> Option<EngineId> {
        self.inner.engines.read().await.active_id()
    }

    pub fn delete_document(&self, document_id: DocumentId) -> Result<(), AppError> {
        let inner = &self.inner;
        inner.forget_background(document_id);
        inner.lock_passwords().remove(&document_id);
        inner.services.documents.delete_document(document_id)?;
        Ok(())
    }

    pub fn retranslate_document(&self, document_id: DocumentId) -> Result<(), AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        inner.forget_background(document_id);
        inner
            .services
            .translations
            .forget_translations(document_id, &document.target_lang)?;
        if inner.persisted_status(document_id)?.is_some() {
            inner.save_status(document_id, BackgroundStatus::Paused)?;
        }
        Ok(())
    }

    pub fn document_health(&self, document_id: DocumentId) -> Result<DocumentHealth, AppError> {
        let mut health = DocumentHealth {
            document_id,
            scanned: Vec::new(),
            damaged: Vec::new(),
        };
        for (section, condition) in self
            .inner
            .services
            .documents
            .section_conditions(document_id)?
        {
            match condition {
                SectionCondition::Scanned => health.scanned.push(section),
                SectionCondition::Damaged => health.damaged.push(section),
            }
        }
        Ok(health)
    }

    pub fn library_health(&self) -> Result<Vec<DocumentHealth>, AppError> {
        self.inner
            .services
            .documents
            .documents()?
            .iter()
            .map(|document| self.document_health(document.id))
            .collect()
    }

    pub async fn retry_damaged(&self, document_id: DocumentId) -> Result<DocumentHealth, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        for section in self.document_health(document_id)?.damaged {
            inner
                .services
                .documents
                .forget_section(document_id, section)?;
            inner.ensure_section(&document, section).await?;
        }
        self.document_health(document_id)
    }

    pub fn library(&self) -> Result<Vec<DocumentRecord>, AppError> {
        Ok(self.inner.services.documents.documents()?)
    }

    pub async fn open_document(
        &self,
        path: PathBuf,
        password: Option<DocumentPassword>,
    ) -> Result<DocumentRecord, AppError> {
        let inner = &self.inner;
        let info = inner.probe(path.clone(), password.clone()).await?;
        let mut record = inner.services.documents.upsert_document(&NewDocument {
            info,
            path,
            source_lang: None,
            target_lang: inner.lock_default_target().clone(),
            opened_at: inner.services.clock.now(),
        })?;
        if let Some(password) = password {
            inner.lock_passwords().insert(record.id, password);
        }
        inner.report_import(
            record.id,
            ImportStage::Opened {
                sections: record.section_count,
            },
        );
        if record.source_lang.is_none() {
            let detected = inner.detect_language(&record).await?;
            inner
                .services
                .documents
                .set_source_lang(record.id, &detected)?;
            record.source_lang = Some(detected);
        }
        Ok(record)
    }

    pub async fn unlock_document(
        &self,
        document_id: DocumentId,
        password: DocumentPassword,
    ) -> Result<(), AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        inner.probe(document.path, Some(password.clone())).await?;
        inner.lock_passwords().insert(document_id, password);
        Ok(())
    }

    pub async fn render_section(
        &self,
        document_id: DocumentId,
        section: u32,
        width_px: u32,
    ) -> Result<RenderedPage, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        if section >= document.section_count {
            return Err(AppError::SectionOutOfRange);
        }
        let renderer = inner.services.renderer.clone();
        let password = inner.lock_passwords().get(&document_id).cloned();
        let width = clamp_render_width(width_px);
        Ok(tokio::task::spawn_blocking(move || {
            renderer.render_section(&document.path, section, width, password.as_ref())
        })
        .await
        .map_err(|_| AppError::TaskFailed)??)
    }

    pub async fn page_regions(
        &self,
        document_id: DocumentId,
        section: u32,
    ) -> Result<Vec<BlockRegion>, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let renderer = inner.services.renderer.clone();
        let password = inner.lock_passwords().get(&document_id).cloned();
        let path = document.path.clone();
        let size = tokio::task::spawn_blocking(move || {
            renderer.page_size(&path, section, password.as_ref())
        })
        .await
        .map_err(|_| AppError::TaskFailed)?;
        let Ok(size) = size else {
            return Ok(Vec::new());
        };
        Ok(blocks
            .iter()
            .filter_map(|block| {
                let region = page_fraction(block.rect?, size)?;
                Some(BlockRegion {
                    block_id: block.id,
                    region,
                })
            })
            .collect())
    }

    pub async fn figure_image(
        &self,
        document_id: DocumentId,
        section: u32,
        block_id: BlockId,
        width_px: u32,
    ) -> Result<RenderedPage, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        if section >= document.section_count {
            return Err(AppError::SectionOutOfRange);
        }
        let blocks = inner.ensure_section(&document, section).await?;
        let (block, _) = find_with_previous(&blocks, block_id, inner.skip_policy())?;
        if block.rect.is_some() {
            return inner.region_image(&document, &block, width_px).await;
        }
        let figure = blocks
            .iter()
            .take_while(|candidate| candidate.id != block.id)
            .filter(|candidate| candidate.kind == BlockKind::Figure)
            .count();
        let figure = u32::try_from(figure).map_err(|_| AppError::SectionOutOfRange)?;
        let renderer = inner.services.renderer.clone();
        let path = document.path.clone();
        let width = clamp_render_width(width_px);
        Ok(tokio::task::spawn_blocking(move || {
            renderer.embedded_image(&path, section, figure, width)
        })
        .await
        .map_err(|_| AppError::TaskFailed)??)
    }

    pub async fn open_section(
        &self,
        document_id: DocumentId,
        section: u32,
    ) -> Result<SectionView, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        if section >= document.section_count {
            return Err(AppError::SectionOutOfRange);
        }
        let blocks = inner.ensure_section(&document, section).await?;
        inner
            .services
            .documents
            .save_position(document_id, section, inner.services.clock.now())?;
        inner.lock_queue().set_visible(document_id, section);
        inner.clear_failures(&blocks);
        let views = inner
            .views_enqueueing(&document, &blocks, Priority::Visible)
            .await?;
        inner.wake.notify_one();
        let prefetcher = inner.clone();
        tokio::spawn(async move { prefetcher.prefetch_ahead(document, section).await });
        Ok(SectionView {
            document: inner.services.documents.document(document_id)?,
            section,
            blocks: views,
            ocr_flag_below: f32::from_bits(inner.ocr_flag_below_bits.load(Ordering::Relaxed)),
        })
    }

    pub async fn document_overview(
        &self,
        document_id: DocumentId,
    ) -> Result<DocumentOverview, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let version = inner.services.source.extractor_version();
        let mut sections = Vec::with_capacity(document.section_count as usize);
        for section in 0..document.section_count {
            let overview =
                match inner
                    .services
                    .documents
                    .section_blocks(document_id, section, version)?
                {
                    Some(blocks) => inner.section_overview(&document, section, &blocks).await?,
                    None => SectionOverview {
                        section,
                        headings: Vec::new(),
                        progress: SectionProgress::Unknown,
                    },
                };
            sections.push(overview);
        }
        Ok(DocumentOverview {
            document_id,
            sections,
        })
    }

    pub async fn retranslate(
        &self,
        document_id: DocumentId,
        section: u32,
        block_id: BlockId,
    ) -> Result<(), AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let (block, previous) = find_with_previous(&blocks, block_id, inner.skip_policy())?;
        inner.clear_failures(std::slice::from_ref(&block));
        inner.lock_queue().enqueue(QueuedJob {
            document_id,
            block: block.clone(),
            previous,
            priority: Priority::Manual,
            engine: None,
        });
        inner.services.events.emit(DomainEvent::BlockQueued {
            document_id,
            block_id,
        });
        inner.wake.notify_one();
        Ok(())
    }

    pub async fn has_basic_engine(&self) -> bool {
        self.inner.engines.read().await.basic_id().is_some()
    }

    pub async fn translate_with_basic(
        &self,
        document_id: DocumentId,
        section: u32,
        block_id: BlockId,
    ) -> Result<(), AppError> {
        let inner = &self.inner;
        let basic = inner
            .engines
            .read()
            .await
            .basic_id()
            .ok_or(AppError::BasicUnavailable)?;
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let (block, previous) = find_with_previous(&blocks, block_id, inner.skip_policy())?;
        inner.clear_failures(std::slice::from_ref(&block));
        inner.lock_queue().enqueue(QueuedJob {
            document_id,
            block,
            previous,
            priority: Priority::Manual,
            engine: Some(basic),
        });
        inner.services.events.emit(DomainEvent::BlockQueued {
            document_id,
            block_id,
        });
        inner.wake.notify_one();
        Ok(())
    }

    pub async fn edit_block(
        &self,
        document_id: DocumentId,
        section: u32,
        block_id: BlockId,
        text: String,
    ) -> Result<BlockView, AppError> {
        let inner = &self.inner;
        if text.trim().is_empty() {
            return Err(AppError::EmptyEdit);
        }
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, section).await?;
        let (block, _) = find_with_previous(&blocks, block_id, inner.skip_policy())?;
        let edit = UserEdit {
            text,
            edited_at: inner.services.clock.now(),
        };
        inner.services.translations.save_user_edit(
            document_id,
            &block.text_hash,
            &document.target_lang,
            &edit,
        )?;
        let shown = inner.display_for(&document, &block).await?;
        Ok(BlockView {
            block,
            display: shown.display,
            provenance: shown.provenance,
            state: BlockState::Done,
            edited_at: shown.edited_at,
        })
    }
}

impl Drop for Iris {
    fn drop(&mut self) {
        self.worker.abort();
    }
}

impl Inner {
    fn lock_queue(&self) -> MutexGuard<'_, QueueState> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_default_target(&self) -> MutexGuard<'_, LanguageCode> {
        self.default_target
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_passwords(&self) -> MutexGuard<'_, HashMap<DocumentId, DocumentPassword>> {
        self.passwords
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    async fn probe(
        &self,
        path: PathBuf,
        password: Option<DocumentPassword>,
    ) -> Result<DocumentInfo, AppError> {
        let source = self.services.source.clone();
        Ok(
            tokio::task::spawn_blocking(move || source.probe(&path, password.as_ref()))
                .await
                .map_err(|_| AppError::TaskFailed)??,
        )
    }

    fn lock_failures(&self) -> MutexGuard<'_, HashMap<BlockId, FailureReason>> {
        self.failures.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn clear_failures(&self, blocks: &[Block]) {
        let mut failures = self.lock_failures();
        for block in blocks {
            failures.remove(&block.id);
        }
    }

    async fn run(inner: Arc<Inner>) {
        loop {
            let has_engine = inner.engines.read().await.active().is_some();
            let next = if has_engine {
                inner.lock_queue().take_next()
            } else {
                None
            };
            let Some((job, token)) = next else {
                inner.wake.notified().await;
                continue;
            };
            tokio::select! {
                biased;
                () = token.cancelled() => {}
                () = inner.process(&job) => {}
            }
            inner.lock_queue().finish(job.block.id);
            inner.note_finished(&job).await;
        }
    }

    async fn detect_language(&self, document: &DocumentRecord) -> Result<LanguageCode, AppError> {
        let fixed = self
            .fixed_source
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(fixed) = fixed {
            return Ok(fixed);
        }
        let mut sample = String::new();
        let mut scanned: u32 = 0;
        let sampled = document.section_count.min(LANGUAGE_SAMPLE_SECTIONS);
        for section in 0..sampled {
            self.report_import(
                document.id,
                ImportStage::Reading {
                    section,
                    sample: sampled,
                },
            );
            for block in self.ensure_section(document, section).await? {
                if self.translatable(&block) {
                    sample.push_str(&block.text);
                    sample.push('\n');
                }
            }
            if self.scanned_section(document, section).await {
                scanned += 1;
                self.services.documents.mark_section(
                    document.id,
                    section,
                    SectionCondition::Scanned,
                )?;
            }
        }
        self.report_import(
            document.id,
            ImportStage::Scanned {
                scanned,
                sample: sampled,
            },
        );
        Ok(detect(&sample).unwrap_or_else(|| self.settings.fallback_source.clone()))
    }

    async fn scanned_section(&self, document: &DocumentRecord, section: u32) -> bool {
        let source = self.services.source.clone();
        let password = self.lock_passwords().get(&document.id).cloned();
        let path = document.path.clone();
        tokio::task::spawn_blocking(move || {
            source.is_scanned_section(&path, section, password.as_ref())
        })
        .await
        .unwrap_or(false)
    }

    fn report_import(&self, document_id: DocumentId, stage: ImportStage) {
        self.services
            .events
            .emit(DomainEvent::DocumentImport { document_id, stage });
    }

    async fn ensure_section(
        &self,
        document: &DocumentRecord,
        section: u32,
    ) -> Result<Vec<Block>, AppError> {
        let documents = &self.services.documents;
        let version = self.services.source.extractor_version();
        if let Some(blocks) = documents.section_blocks(document.id, section, version)? {
            return Ok(blocks);
        }
        let source = self.services.source.clone();
        let renderer = self.services.renderer.clone();
        let path = document.path.clone();
        let password = self.lock_passwords().get(&document.id).cloned();
        let paged = document.section_kind == SectionKind::Page;
        let (extracted, damaged) = tokio::task::spawn_blocking(move || {
            match source.extract_section(&path, section, password.as_ref()) {
                Err(SourceError::Unreadable) if paged => renderer
                    .page_size(&path, section, password.as_ref())
                    .map(|size| (vec![whole_page_figure(size)], true))
                    .map_err(|_| SourceError::Unreadable),
                other => other.map(|blocks| (blocks, false)),
            }
        })
        .await
        .map_err(|_| AppError::TaskFailed)??;
        let blocks = documents.save_section(document.id, section, version, &extracted)?;
        if damaged {
            documents.mark_section(document.id, section, SectionCondition::Damaged)?;
        }
        Ok(blocks)
    }

    fn pair(&self, document: &DocumentRecord) -> LanguagePair {
        let source = document
            .source_lang
            .clone()
            .unwrap_or_else(|| self.settings.fallback_source.clone());
        LanguagePair::new(source, document.target_lang.clone())
    }

    fn applied_glossary(
        &self,
        document: &DocumentRecord,
        pair: &LanguagePair,
        text: &str,
    ) -> Result<AppliedGlossary, AppError> {
        let repo = &self.services.glossary;
        let global = Glossary::new(pair.clone(), repo.terms(GlossaryScope::Global, pair)?);
        let own = Glossary::new(
            pair.clone(),
            repo.terms(GlossaryScope::Document(document.id), pair)?,
        );
        Ok(Glossary::effective(&global, &own).applied_to(text))
    }

    async fn expectation(
        &self,
        block: &Block,
        pair: &LanguagePair,
        applied: &AppliedGlossary,
    ) -> Expectation {
        let engines = self.engines.read().await;
        Expectation {
            text_hash: block.text_hash,
            pair: pair.clone(),
            prompt_versions: engines.prompt_versions(),
            glossary_hash: applied.hash(),
            active_engine: engines.active_id(),
        }
    }

    async fn display_for(
        &self,
        document: &DocumentRecord,
        block: &Block,
    ) -> Result<Shown, AppError> {
        if !self.translatable(block) {
            return Ok(Shown {
                display: Display::Source,
                provenance: None,
                edited_at: None,
            });
        }
        let pair = self.pair(document);
        let applied = self.applied_glossary(document, &pair, &block.text)?;
        let expectation = self.expectation(block, &pair, &applied).await;
        let edit = self.services.translations.user_edit(
            document.id,
            &block.text_hash,
            &document.target_lang,
        )?;
        let stored = self
            .services
            .translations
            .translations(&block.text_hash, &pair)?;
        Ok(Shown {
            display: select_display(&expectation, edit.as_ref(), &stored),
            provenance: select_provenance(&expectation, edit.as_ref(), &stored),
            edited_at: edit.as_ref().map(|edit| edit.edited_at),
        })
    }

    async fn section_overview(
        &self,
        document: &DocumentRecord,
        section: u32,
        blocks: &[Block],
    ) -> Result<SectionOverview, AppError> {
        let mut headings = Vec::new();
        let mut translated: u32 = 0;
        let mut translatable: u32 = 0;
        for block in blocks {
            let shown = self.display_for(document, block).await?;
            if self.translatable(block) {
                translatable += 1;
                if matches!(
                    shown.display,
                    Display::Translated { .. } | Display::UserEdit { .. }
                ) {
                    translated += 1;
                }
            }
            if block.kind == BlockKind::Heading {
                headings.push(OutlineHeading {
                    block_id: block.id,
                    text: block.text.clone(),
                    translation: shown_text(shown.display),
                });
            }
        }
        Ok(SectionOverview {
            section,
            headings,
            progress: SectionProgress::Known {
                translated,
                translatable,
            },
        })
    }

    async fn views_enqueueing(
        &self,
        document: &DocumentRecord,
        blocks: &[Block],
        priority: Priority,
    ) -> Result<Vec<BlockView>, AppError> {
        let mut views = Vec::with_capacity(blocks.len());
        let mut previous: Option<Block> = None;
        for block in blocks {
            let shown = self.display_for(document, block).await?;
            let translatable = self.translatable(block);
            let state = if !translatable {
                BlockState::Untranslatable
            } else if matches!(
                shown.display,
                Display::Translated { .. } | Display::UserEdit { .. }
            ) {
                BlockState::Done
            } else {
                let mut queue = self.lock_queue();
                if queue.is_in_flight(block.id) {
                    BlockState::Translating
                } else {
                    queue.enqueue(QueuedJob {
                        document_id: document.id,
                        block: block.clone(),
                        previous: previous.clone(),
                        priority,
                        engine: None,
                    });
                    BlockState::Queued
                }
            };
            if translatable {
                previous = Some(block.clone());
            }
            views.push(BlockView {
                block: block.clone(),
                display: shown.display,
                provenance: shown.provenance,
                state,
                edited_at: shown.edited_at,
            });
        }
        Ok(views)
    }

    async fn prefetch_ahead(&self, document: DocumentRecord, visible: u32) {
        for section in visible + 1..document.section_count {
            let Some(priority) =
                priority_for_section(section, visible, self.lock_queue().look_ahead(), false)
            else {
                return;
            };
            if self.lock_queue().visible() != Some((document.id, visible)) {
                return;
            }
            let Ok(blocks) = self.ensure_section(&document, section).await else {
                return;
            };
            if self
                .views_enqueueing(&document, &blocks, priority)
                .await
                .is_err()
            {
                return;
            }
            self.wake.notify_one();
        }
    }

    async fn process(self: &Arc<Self>, job: &QueuedJob) {
        let block_id = job.block.id;
        let document_id = job.document_id;
        if let Err(reason) = self.translate_job(job).await {
            self.lock_failures().insert(block_id, reason);
            self.services.events.emit(DomainEvent::BlockFailed {
                document_id,
                block_id,
                reason,
            });
            if reason.is_transient() {
                self.park(job.clone());
            }
        }
    }

    fn lock_parked(&self) -> MutexGuard<'_, Vec<QueuedJob>> {
        self.parked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn park(self: &Arc<Self>, job: QueuedJob) {
        let mut parked = self.lock_parked();
        let first = parked.is_empty();
        parked.push(job);
        if first {
            tokio::spawn(self.clone().recover());
        }
    }

    async fn recover(self: Arc<Self>) {
        loop {
            tokio::time::sleep(self.settings.recovery_interval).await;
            let engine = self.engines.read().await.active();
            let Some(engine) = engine else { continue };
            if engine.is_available().await {
                break;
            }
        }
        let jobs = std::mem::take(&mut *self.lock_parked());
        for job in jobs {
            self.lock_failures().remove(&job.block.id);
            let queued = DomainEvent::BlockQueued {
                document_id: job.document_id,
                block_id: job.block.id,
            };
            if self.lock_queue().requeue(job) {
                self.services.events.emit(queued);
            }
        }
        self.wake.notify_one();
    }

    async fn translate_job(&self, job: &QueuedJob) -> Result<(), FailureReason> {
        let storage = |_| FailureReason::Storage;
        let document = self
            .services
            .documents
            .document(job.document_id)
            .map_err(storage)?;
        let pair = self.pair(&document);
        let applied = self
            .applied_glossary(&document, &pair, &job.block.text)
            .map_err(|_| FailureReason::Storage)?;
        let engines = self.engines.read().await.clone();
        let mut engine = job
            .engine
            .as_ref()
            .and_then(|id| engines.get(id))
            .or_else(|| engines.active())
            .ok_or(FailureReason::EngineUnavailable)?;
        if job.priority != Priority::Manual {
            let shown = self
                .display_for(&document, &job.block)
                .await
                .map_err(|_| FailureReason::Storage)?;
            if matches!(
                shown.display,
                Display::Translated { .. } | Display::UserEdit { .. }
            ) {
                self.emit_translated(job, shown);
                return Ok(());
            }
        }
        let context = self
            .context_before(&document, &job.block, job.previous.as_ref())
            .await;
        let request = TranslateRequest {
            text: job.block.text.clone(),
            pair: pair.clone(),
            context,
            glossary: applied.terms().to_vec(),
            kind: RequestKind::Paragraph,
            instruction: None,
        };
        let request = self.table_request(&document, &job.block, request).await;
        let expectation = self.expectation(&job.block, &pair, &applied).await;
        loop {
            let descriptor = engine.descriptor().clone();
            self.services.events.emit(DomainEvent::BlockTranslating {
                document_id: job.document_id,
                block_id: job.block.id,
                engine: descriptor.id.clone(),
            });
            let started = Instant::now();
            match attempt_block(engine.as_ref(), &request, &job.block).await {
                Ok(text) => {
                    let duration_ms =
                        u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
                    let stored = StoredTranslation {
                        key: expectation.key_for(descriptor.id.clone(), engine.prompt_version()),
                        text,
                        tier: descriptor.tier,
                        created_at: self.services.clock.now(),
                        duration_ms,
                    };
                    self.services
                        .translations
                        .save_translation(&stored)
                        .map_err(storage)?;
                    let shown = self
                        .display_for(&document, &job.block)
                        .await
                        .map_err(|_| FailureReason::Storage)?;
                    self.emit_translated(job, shown);
                    return Ok(());
                }
                Err(AttemptError::Implausible) => return Err(FailureReason::InvalidOutput),
                Err(AttemptError::Engine(error)) => {
                    let next = next_fallback(&descriptor.id, &engines.descriptors())
                        .and_then(|id| engines.get(&id))
                        .ok_or_else(|| failure_reason(&error))?;
                    self.services.events.emit(DomainEvent::EngineSwitched {
                        from: descriptor.id.clone(),
                        to: next.descriptor().id.clone(),
                    });
                    engine = next;
                }
            }
        }
    }

    fn skip_policy(&self) -> SkipPolicy {
        *self
            .skip_policy
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn translatable(&self, block: &Block) -> bool {
        block.is_translatable(self.skip_policy())
    }

    async fn context_before(
        &self,
        document: &DocumentRecord,
        block: &Block,
        previous: Option<&Block>,
    ) -> Option<String> {
        let wanted =
            usize::try_from(self.context_paragraphs.load(Ordering::Relaxed)).unwrap_or(usize::MAX);
        let preceding: Vec<Block> = match wanted {
            0 => Vec::new(),
            1 => previous.into_iter().cloned().collect(),
            _ => {
                let blocks = self.ensure_section(document, block.section).await.ok()?;
                let position = blocks
                    .iter()
                    .position(|candidate| candidate.id == block.id)?;
                let policy = self.skip_policy();
                let mut nearest: Vec<Block> = blocks[..position]
                    .iter()
                    .rev()
                    .filter(|candidate| candidate.is_translatable(policy))
                    .take(wanted)
                    .cloned()
                    .collect();
                nearest.reverse();
                nearest
            }
        };
        let mut texts = Vec::with_capacity(preceding.len());
        for block in preceding.iter().filter(|block| block.serves_as_context()) {
            if let Ok(Shown {
                display: Display::Translated { text, .. } | Display::UserEdit { text },
                ..
            }) = self.display_for(document, block).await
            {
                texts.push(text);
            }
        }
        (!texts.is_empty()).then(|| texts.join(CONTEXT_SEPARATOR))
    }

    async fn region_image(
        &self,
        document: &DocumentRecord,
        block: &Block,
        width_px: u32,
    ) -> Result<RenderedPage, AppError> {
        let region = block.rect.ok_or(SourceError::BackendUnavailable)?;
        let renderer = self.services.renderer.clone();
        let password = self.lock_passwords().get(&document.id).cloned();
        let path = document.path.clone();
        let section = block.section;
        let width = clamp_render_width(width_px);
        Ok(tokio::task::spawn_blocking(move || {
            renderer.render_region(&path, section, region, width, password.as_ref())
        })
        .await
        .map_err(|_| AppError::TaskFailed)??)
    }

    async fn table_request(
        &self,
        document: &DocumentRecord,
        block: &Block,
        request: TranslateRequest,
    ) -> TranslateRequest {
        if block.kind != BlockKind::Table {
            return request;
        }
        let Ok(grid) = TableGrid::from_json(&block.text) else {
            return request;
        };
        TranslateRequest {
            text: table_request_text(&grid),
            context: self.caption_context(document, block).await,
            kind: RequestKind::TableJson,
            ..request
        }
    }

    async fn caption_context(&self, document: &DocumentRecord, block: &Block) -> Option<String> {
        let version = self.services.source.extractor_version();
        let blocks = self
            .services
            .documents
            .section_blocks(document.id, block.section, version)
            .ok()
            .flatten()?;
        let index = blocks.iter().position(|other| other.id == block.id)?;
        let is_caption =
            |other: &&Block| other.kind == BlockKind::Caption && !other.text.trim().is_empty();
        let caption = index
            .checked_sub(1)
            .and_then(|before| blocks.get(before))
            .filter(is_caption)
            .or_else(|| blocks.get(index + 1).filter(is_caption))?;
        match self.display_for(document, caption).await {
            Ok(Shown {
                display: Display::Translated { text, .. } | Display::UserEdit { text },
                ..
            }) => Some(text),
            _ => Some(caption.text.clone()),
        }
    }

    fn emit_translated(&self, job: &QueuedJob, shown: Shown) {
        self.services.events.emit(DomainEvent::BlockTranslated {
            document_id: job.document_id,
            block_id: job.block.id,
            display: shown.display,
            provenance: shown.provenance,
        });
    }
}

async fn attempt(
    engine: &dyn TranslationEngine,
    request: &TranslateRequest,
) -> Result<String, AttemptError> {
    let without_context = TranslateRequest {
        context: None,
        ..request.clone()
    };
    for attempt_number in 0..TRANSLATION_ATTEMPTS {
        let sent = if attempt_number == 0 {
            request
        } else {
            &without_context
        };
        let output = engine.translate(sent).await.map_err(AttemptError::Engine)?;
        if is_plausible(&request.text, &output, &request.pair) {
            return Ok(output.trim().to_owned());
        }
    }
    Err(AttemptError::Implausible)
}

async fn attempt_block(
    engine: &dyn TranslationEngine,
    request: &TranslateRequest,
    block: &Block,
) -> Result<String, AttemptError> {
    if block.kind != BlockKind::Table {
        return attempt(engine, request).await;
    }
    let grid = TableGrid::from_json(&block.text).map_err(|_| AttemptError::Implausible)?;
    let whole = if translates_tables_cell_by_cell(engine.descriptor()) {
        None
    } else {
        attempt_whole_table(engine, request, &grid).await?
    };
    let translated = match whole {
        Some(translated) => translated,
        None => attempt_cells(engine, request, &grid).await?,
    };
    Ok(translated.to_json())
}

async fn attempt_whole_table(
    engine: &dyn TranslationEngine,
    request: &TranslateRequest,
    grid: &TableGrid,
) -> Result<Option<TableGrid>, AttemptError> {
    for _ in 0..TRANSLATION_ATTEMPTS {
        let output = engine
            .translate(request)
            .await
            .map_err(AttemptError::Engine)?;
        if let Ok(translated) = apply_table_response(grid, &output) {
            return Ok(Some(translated));
        }
    }
    Ok(None)
}

async fn attempt_cells(
    engine: &dyn TranslationEngine,
    request: &TranslateRequest,
    grid: &TableGrid,
) -> Result<TableGrid, AttemptError> {
    let mut translations = Vec::new();
    for (id, text) in translatable_cells(grid) {
        let cell_request = TranslateRequest {
            text,
            context: None,
            kind: RequestKind::Paragraph,
            ..request.clone()
        };
        let output = engine
            .translate(&cell_request)
            .await
            .map_err(AttemptError::Engine)?;
        translations.push((id, output.trim().to_owned()));
    }
    apply_cell_translations(grid, translations).map_err(|_| AttemptError::Implausible)
}

fn failure_reason(error: &EngineError) -> FailureReason {
    match error {
        EngineError::Unavailable | EngineError::EndpointNotAllowed => {
            FailureReason::EngineUnavailable
        }
        EngineError::Timeout => FailureReason::Timeout,
        EngineError::Rejected { .. } => FailureReason::Rejected,
        EngineError::InvalidResponse => FailureReason::InvalidOutput,
    }
}

fn shown_text(display: Display) -> Option<String> {
    match display {
        Display::Translated { text, .. }
        | Display::UserEdit { text }
        | Display::Stale { text, .. } => Some(text),
        Display::Source => None,
    }
}

fn find_with_previous(
    blocks: &[Block],
    block_id: BlockId,
    policy: SkipPolicy,
) -> Result<(Block, Option<Block>), AppError> {
    let index = blocks
        .iter()
        .position(|block| block.id == block_id)
        .ok_or(AppError::BlockNotFound)?;
    let previous = blocks[..index]
        .iter()
        .rev()
        .find(|block| block.is_translatable(policy))
        .cloned();
    Ok((blocks[index].clone(), previous))
}
