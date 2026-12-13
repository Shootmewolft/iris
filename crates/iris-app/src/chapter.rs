use iris_domain::library::DocumentId;
use iris_domain::queue::Priority;

use crate::{AppError, BlockState, Iris};

impl Iris {
    pub async fn translate_sections(
        &self,
        document_id: DocumentId,
        first: u32,
        last: u32,
    ) -> Result<u32, AppError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        if first > last || last >= document.section_count {
            return Err(AppError::SectionOutOfRange);
        }
        let mut queued = 0;
        for section in first..=last {
            let blocks = inner.ensure_section(&document, section).await?;
            let views = inner
                .views_enqueueing(&document, &blocks, Priority::Manual)
                .await?;
            queued += views
                .iter()
                .filter(|view| view.state == BlockState::Queued)
                .count();
        }
        inner.wake.notify_one();
        Ok(u32::try_from(queued).unwrap_or(u32::MAX))
    }
}
