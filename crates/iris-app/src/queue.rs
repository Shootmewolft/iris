use std::collections::HashSet;

use iris_domain::engine::EngineId;
use iris_domain::library::{Block, BlockId, DocumentId};
use iris_domain::queue::{Job, Priority, is_obsolete, priority_for_section, sort_jobs};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub(crate) struct QueuedJob {
    pub(crate) document_id: DocumentId,
    pub(crate) block: Block,
    pub(crate) previous: Option<Block>,
    pub(crate) priority: Priority,
    pub(crate) engine: Option<EngineId>,
}

struct InFlight {
    job: QueuedJob,
    token: CancellationToken,
}

#[derive(Default)]
pub(crate) struct QueueState {
    visible: Option<(DocumentId, u32)>,
    pending: Vec<QueuedJob>,
    in_flight: Option<InFlight>,
    look_ahead: u32,
    background: HashSet<DocumentId>,
}

impl QueueState {
    pub(crate) fn new(look_ahead: u32) -> Self {
        Self {
            look_ahead,
            ..Self::default()
        }
    }

    pub(crate) fn look_ahead(&self) -> u32 {
        self.look_ahead
    }

    pub(crate) fn set_look_ahead(&mut self, look_ahead: u32) {
        self.look_ahead = look_ahead;
        if let Some((document_id, section)) = self.visible {
            self.set_visible(document_id, section);
        }
    }

    pub(crate) fn visible(&self) -> Option<(DocumentId, u32)> {
        self.visible
    }

    pub(crate) fn set_visible(&mut self, document_id: DocumentId, section: u32) {
        self.visible = Some((document_id, section));
        let pending = std::mem::take(&mut self.pending);
        self.pending = pending
            .into_iter()
            .filter(|job| !self.obsolete(job))
            .map(|job| self.settled(job))
            .collect();
        let in_flight_obsolete = self
            .in_flight
            .as_ref()
            .is_some_and(|flight| self.obsolete(&flight.job));
        if in_flight_obsolete && let Some(flight) = &self.in_flight {
            flight.token.cancel();
        }
    }

    fn obsolete(&self, job: &QueuedJob) -> bool {
        if job.priority == Priority::Manual {
            return false;
        }
        let translate_all = self.background.contains(&job.document_id);
        match self.visible {
            Some((document_id, section)) if document_id == job.document_id => is_obsolete(
                &as_domain_job(job, 0),
                section,
                self.look_ahead,
                translate_all,
            ),
            _ => !translate_all,
        }
    }

    fn settled(&self, mut job: QueuedJob) -> QueuedJob {
        if job.priority == Priority::Manual || !self.background.contains(&job.document_id) {
            return job;
        }
        let rule = match self.visible {
            Some((document_id, section)) if document_id == job.document_id => {
                priority_for_section(job.block.section, section, self.look_ahead, true)
            }
            _ => Some(Priority::Background),
        };
        if let Some(rule) = rule
            && rule < job.priority
        {
            job.priority = rule;
        }
        job
    }

    pub(crate) fn add_background(&mut self, document_id: DocumentId) {
        self.background.insert(document_id);
    }

    pub(crate) fn remove_background(&mut self, document_id: DocumentId) {
        self.background.remove(&document_id);
        self.pending
            .retain(|job| job.document_id != document_id || job.priority != Priority::Background);
    }

    pub(crate) fn forget_document(&mut self, document_id: DocumentId) {
        self.background.remove(&document_id);
        self.pending.retain(|job| job.document_id != document_id);
        if let Some(flight) = &self.in_flight
            && flight.job.document_id == document_id
        {
            flight.token.cancel();
        }
        if self
            .visible
            .is_some_and(|(visible, _)| visible == document_id)
        {
            self.visible = None;
        }
    }

    pub(crate) fn has_work_for(&self, document_id: DocumentId) -> bool {
        self.pending
            .iter()
            .any(|job| job.document_id == document_id)
            || self
                .in_flight
                .as_ref()
                .is_some_and(|flight| flight.job.document_id == document_id)
    }

    pub(crate) fn enqueue(&mut self, job: QueuedJob) {
        if self.in_flight.as_ref().is_some_and(|flight| {
            flight.job.block.id == job.block.id && job.priority != Priority::Manual
        }) {
            return;
        }
        if let Some(existing) = self
            .pending
            .iter_mut()
            .find(|queued| queued.block.id == job.block.id)
        {
            if job.priority > existing.priority {
                existing.priority = job.priority;
            }
            return;
        }
        self.pending.push(job);
    }

    pub(crate) fn requeue(&mut self, job: QueuedJob) -> bool {
        if self.obsolete(&job) {
            return false;
        }
        self.enqueue(job);
        true
    }

    pub(crate) fn is_in_flight(&self, block_id: BlockId) -> bool {
        self.in_flight
            .as_ref()
            .is_some_and(|flight| flight.job.block.id == block_id)
    }

    pub(crate) fn take_next(&mut self) -> Option<(QueuedJob, CancellationToken)> {
        if self.in_flight.is_some() || self.pending.is_empty() {
            return None;
        }
        let visible_section = self.visible.map_or(0, |(_, section)| section);
        let mut order: Vec<Job> = self
            .pending
            .iter()
            .enumerate()
            .map(|(index, job)| as_domain_job(job, index))
            .collect();
        sort_jobs(&mut order, visible_section);
        let first = order.first()?;
        let index = usize::try_from(first.block_id).ok()?;
        let job = self.pending.remove(index);
        let token = CancellationToken::new();
        self.in_flight = Some(InFlight {
            job: job.clone(),
            token: token.clone(),
        });
        Some((job, token))
    }

    pub(crate) fn finish(&mut self, block_id: BlockId) {
        if self.is_in_flight(block_id) {
            self.in_flight = None;
        }
    }
}

fn as_domain_job(job: &QueuedJob, index: usize) -> Job {
    Job::new(
        index as u64,
        job.block.section,
        job.block.order,
        job.priority,
    )
}
