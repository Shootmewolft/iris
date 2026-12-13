use serde::{Deserialize, Serialize};

pub const DEFAULT_LOOK_AHEAD: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    Background,
    Ahead,
    Manual,
    Visible,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub block_id: u64,
    pub section: u32,
    pub order: u32,
    pub priority: Priority,
}

impl Job {
    pub fn new(block_id: u64, section: u32, order: u32, priority: Priority) -> Self {
        Self {
            block_id,
            section,
            order,
            priority,
        }
    }
}

pub fn priority_for_section(
    section: u32,
    visible: u32,
    look_ahead: u32,
    translate_all: bool,
) -> Option<Priority> {
    if section == visible {
        Some(Priority::Visible)
    } else if section > visible && section - visible <= look_ahead {
        Some(Priority::Ahead)
    } else if translate_all {
        Some(Priority::Background)
    } else {
        None
    }
}

pub fn is_obsolete(job: &Job, visible: u32, look_ahead: u32, translate_all: bool) -> bool {
    job.priority != Priority::Manual
        && priority_for_section(job.section, visible, look_ahead, translate_all).is_none()
}

pub fn sort_jobs(jobs: &mut [Job], visible: u32) {
    jobs.sort_by(|a, b| {
        b.priority
            .cmp(&a.priority)
            .then_with(|| {
                a.section
                    .abs_diff(visible)
                    .cmp(&b.section.abs_diff(visible))
            })
            .then_with(|| (a.section, a.order).cmp(&(b.section, b.order)))
    });
}
