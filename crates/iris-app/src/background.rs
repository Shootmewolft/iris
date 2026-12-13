use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use iris_domain::events::DomainEvent;
use iris_domain::library::{Block, BlockId, DocumentId, DocumentRecord};
use iris_domain::ports::{BackgroundRequest, BackgroundStatus};
use iris_domain::queue::Priority;
use iris_domain::translation::Display;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

use crate::queue::QueuedJob;
use crate::{AppError, Inner, Iris};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BackgroundProgress {
    pub document_id: DocumentId,
    pub status: BackgroundStatus,
    pub translated: u32,
    pub total: u32,
}

struct Tracked {
    status: BackgroundStatus,
    translatable: HashSet<BlockId>,
    translated: HashSet<BlockId>,
}

impl Tracked {
    fn new(status: BackgroundStatus) -> Self {
        Self {
            status,
            translatable: HashSet::new(),
            translated: HashSet::new(),
        }
    }

    fn progress(&self, document_id: DocumentId) -> BackgroundProgress {
        BackgroundProgress {
            document_id,
            status: self.status,
            translated: count(self.translated.len()),
            total: count(self.translatable.len()),
        }
    }
}

#[derive(Default)]
pub(crate) struct BackgroundState {
    feeders: Mutex<HashMap<DocumentId, CancellationToken>>,
    tracked: Mutex<HashMap<DocumentId, Tracked>>,
    changed: Notify,
}

impl BackgroundState {
    fn lock_feeders(&self) -> MutexGuard<'_, HashMap<DocumentId, CancellationToken>> {
        self.feeders.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_tracked(&self) -> MutexGuard<'_, HashMap<DocumentId, Tracked>> {
        self.tracked.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Iris {
    pub async fn translate_document(
        &self,
        document_id: DocumentId,
    ) -> Result<BackgroundProgress, AppError> {
        self.inner.start_background(document_id).await
    }

    pub async fn pause_background(
        &self,
        document_id: DocumentId,
    ) -> Result<BackgroundProgress, AppError> {
        let inner = &self.inner;
        let token = inner.background.lock_feeders().remove(&document_id);
        let running = match &token {
            Some(token) => {
                token.cancel();
                true
            }
            None => inner.persisted_status(document_id)? == Some(BackgroundStatus::Running),
        };
        if running {
            inner.lock_queue().remove_background(document_id);
            inner.save_status(document_id, BackgroundStatus::Paused)?;
            inner.background.changed.notify_waiters();
        }
        inner.progress_of(document_id).await
    }

    pub async fn resume_background_requests(&self) -> Result<u32, AppError> {
        let mut resumed: u32 = 0;
        for request in self.inner.services.background.background_requests()? {
            if request.status == BackgroundStatus::Running {
                self.inner.start_background(request.document_id).await?;
                resumed += 1;
            }
        }
        Ok(resumed)
    }

    pub async fn background_progress(
        &self,
        document_id: DocumentId,
    ) -> Result<Option<BackgroundProgress>, AppError> {
        if self.inner.persisted_status(document_id)?.is_none() {
            return Ok(None);
        }
        Ok(Some(self.inner.progress_of(document_id).await?))
    }

    pub async fn background_overview(&self) -> Result<Vec<BackgroundProgress>, AppError> {
        let mut overview = Vec::new();
        for request in self.inner.services.background.background_requests()? {
            overview.push(self.inner.progress_of(request.document_id).await?);
        }
        Ok(overview)
    }
}

impl Inner {
    pub(crate) fn forget_background(&self, document_id: DocumentId) {
        if let Some(token) = self.background.lock_feeders().remove(&document_id) {
            token.cancel();
        }
        self.background.lock_tracked().remove(&document_id);
        self.lock_parked()
            .retain(|job| job.document_id != document_id);
        self.lock_queue().forget_document(document_id);
        self.background.changed.notify_waiters();
    }

    async fn start_background(
        self: &Arc<Self>,
        document_id: DocumentId,
    ) -> Result<BackgroundProgress, AppError> {
        let document = self.services.documents.document(document_id)?;
        self.save_status(document_id, BackgroundStatus::Running)?;
        let token = {
            let mut feeders = self.background.lock_feeders();
            match feeders.entry(document_id) {
                std::collections::hash_map::Entry::Occupied(_) => None,
                std::collections::hash_map::Entry::Vacant(slot) => {
                    let token = CancellationToken::new();
                    slot.insert(token.clone());
                    Some(token)
                }
            }
        };
        self.background
            .lock_tracked()
            .entry(document_id)
            .or_insert_with(|| Tracked::new(BackgroundStatus::Running))
            .status = BackgroundStatus::Running;
        if let Some(token) = token {
            self.lock_queue().add_background(document_id);
            tokio::spawn(self.clone().feed(document, token));
        }
        Ok(self.snapshot(document_id))
    }

    async fn feed(self: Arc<Self>, document: DocumentRecord, token: CancellationToken) {
        let document_id = document.id;
        for section in 0..document.section_count {
            if token.is_cancelled() {
                return;
            }
            if let Ok(blocks) = self.ensure_section(&document, section).await {
                if token.is_cancelled() {
                    return;
                }
                self.tally(&document, &blocks).await;
                self.emit_progress(document_id);
            }
            tokio::task::yield_now().await;
        }
        for section in 0..document.section_count {
            if token.is_cancelled() {
                return;
            }
            let Ok(blocks) = self.ensure_section(&document, section).await else {
                continue;
            };
            if token.is_cancelled() {
                return;
            }
            if self.enqueue_background(&document, &blocks).await > 0 {
                self.wake.notify_one();
                if !self.drained(document_id, &token).await {
                    return;
                }
            }
        }
        {
            let mut feeders = self.background.lock_feeders();
            if token.is_cancelled() {
                return;
            }
            feeders.remove(&document_id);
        }
        self.lock_queue().remove_background(document_id);
        if self
            .save_status(document_id, BackgroundStatus::Completed)
            .is_ok()
        {
            self.emit_progress(document_id);
        }
    }

    async fn enqueue_background(&self, document: &DocumentRecord, blocks: &[Block]) -> u32 {
        let mut enqueued: u32 = 0;
        let mut previous: Option<Block> = None;
        let policy = self.skip_policy();
        for block in blocks.iter().filter(|block| block.is_translatable(policy)) {
            let translated = self
                .display_for(document, block)
                .await
                .is_ok_and(|shown| is_translated(&shown.display));
            if !translated {
                let mut queue = self.lock_queue();
                if !queue.is_in_flight(block.id) {
                    queue.enqueue(QueuedJob {
                        document_id: document.id,
                        block: block.clone(),
                        previous: previous.clone(),
                        priority: Priority::Background,
                        engine: None,
                    });
                    enqueued += 1;
                }
            }
            previous = Some(block.clone());
        }
        enqueued
    }

    async fn drained(&self, document_id: DocumentId, token: &CancellationToken) -> bool {
        loop {
            let notified = self.background.changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if token.is_cancelled() {
                return false;
            }
            if !self.has_background_work(document_id) {
                return true;
            }
            tokio::select! {
                () = &mut notified => {}
                () = token.cancelled() => return false,
            }
        }
    }

    fn has_background_work(&self, document_id: DocumentId) -> bool {
        self.lock_queue().has_work_for(document_id)
            || self
                .lock_parked()
                .iter()
                .any(|job| job.document_id == document_id)
    }

    pub(crate) async fn note_finished(&self, job: &QueuedJob) {
        let tracked = self
            .background
            .lock_tracked()
            .contains_key(&job.document_id);
        if tracked && self.translatable(&job.block) {
            let translated = match self.services.documents.document(job.document_id) {
                Ok(document) => self
                    .display_for(&document, &job.block)
                    .await
                    .is_ok_and(|shown| is_translated(&shown.display)),
                Err(_) => false,
            };
            if let Some(entry) = self.background.lock_tracked().get_mut(&job.document_id) {
                entry.translatable.insert(job.block.id);
                if translated {
                    entry.translated.insert(job.block.id);
                }
            }
            self.emit_progress(job.document_id);
        }
        self.background.changed.notify_waiters();
    }

    async fn tally(&self, document: &DocumentRecord, blocks: &[Block]) {
        let mut translatable = Vec::new();
        let mut translated = Vec::new();
        let policy = self.skip_policy();
        for block in blocks.iter().filter(|block| block.is_translatable(policy)) {
            translatable.push(block.id);
            if self
                .display_for(document, block)
                .await
                .is_ok_and(|shown| is_translated(&shown.display))
            {
                translated.push(block.id);
            }
        }
        if let Some(entry) = self.background.lock_tracked().get_mut(&document.id) {
            entry.translatable.extend(translatable);
            entry.translated.extend(translated);
        }
    }

    async fn progress_of(&self, document_id: DocumentId) -> Result<BackgroundProgress, AppError> {
        if self.background.lock_tracked().contains_key(&document_id) {
            return Ok(self.snapshot(document_id));
        }
        let status = self
            .persisted_status(document_id)?
            .unwrap_or(BackgroundStatus::Paused);
        let document = self.services.documents.document(document_id)?;
        self.background
            .lock_tracked()
            .insert(document_id, Tracked::new(status));
        let version = self.services.source.extractor_version();
        for section in 0..document.section_count {
            if let Some(blocks) =
                self.services
                    .documents
                    .section_blocks(document_id, section, version)?
            {
                self.tally(&document, &blocks).await;
            }
        }
        Ok(self.snapshot(document_id))
    }

    fn snapshot(&self, document_id: DocumentId) -> BackgroundProgress {
        self.background.lock_tracked().get(&document_id).map_or(
            BackgroundProgress {
                document_id,
                status: BackgroundStatus::Running,
                translated: 0,
                total: 0,
            },
            |entry| entry.progress(document_id),
        )
    }

    fn emit_progress(&self, document_id: DocumentId) {
        let progress = self.snapshot(document_id);
        self.services.events.emit(DomainEvent::BackgroundProgress {
            document_id,
            status: progress.status,
            translated: progress.translated,
            total: progress.total,
        });
    }

    pub(crate) fn persisted_status(
        &self,
        document_id: DocumentId,
    ) -> Result<Option<BackgroundStatus>, AppError> {
        Ok(self
            .services
            .background
            .background_requests()?
            .into_iter()
            .find(|request| request.document_id == document_id)
            .map(|request| request.status))
    }

    pub(crate) fn save_status(
        &self,
        document_id: DocumentId,
        status: BackgroundStatus,
    ) -> Result<(), AppError> {
        self.services
            .background
            .save_background_request(&BackgroundRequest {
                document_id,
                status,
                requested_at: self.services.clock.now(),
            })?;
        if let Some(entry) = self.background.lock_tracked().get_mut(&document_id) {
            entry.status = status;
        }
        Ok(())
    }
}

fn is_translated(display: &Display) -> bool {
    matches!(
        display,
        Display::Translated { .. } | Display::UserEdit { .. }
    )
}

fn count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}
