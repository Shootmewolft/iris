use std::collections::HashMap;

use iris_domain::library::{Block, BlockId, DocumentId, DocumentRecord};
use iris_domain::notes::{
    Anchoring, BlockAddress, HighlightColor, NewNote, Note, NoteId, NoteTarget, Span, TextAnchor,
    TextSide, excerpt, reanchor,
};
use iris_domain::ports::StoreError;
use iris_domain::translation::Display;
use thiserror::Error;

use crate::{AppError, Inner, Iris, find_with_previous};

pub const NOTE_EXCERPT_CHARS: usize = 140;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum NotesError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error("note is empty")]
    EmptyNote,
    #[error("selection no longer matches the paragraph")]
    InvalidSelection,
    #[error("note not found")]
    NoteNotFound,
}

impl From<StoreError> for NotesError {
    fn from(error: StoreError) -> Self {
        Self::App(AppError::Store(error))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftTarget {
    Paragraph,
    Passage {
        side: TextSide,
        span: Span,
        quote: String,
        color: HighlightColor,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteDraft {
    pub section: u32,
    pub block_id: BlockId,
    pub target: DraftTarget,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Paragraph,
    Anchored {
        side: TextSide,
        span: Span,
        moved: bool,
    },
    Orphaned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteView {
    pub note: Note,
    pub block_id: Option<BlockId>,
    pub placement: Placement,
    pub excerpt: Option<String>,
}

impl Iris {
    pub async fn add_note(
        &self,
        document_id: DocumentId,
        draft: NoteDraft,
    ) -> Result<NoteView, NotesError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let blocks = inner.ensure_section(&document, draft.section).await?;
        let (block, _) = find_with_previous(&blocks, draft.block_id, inner.skip_policy())?;
        let text = draft.text.trim().to_owned();
        let target = match draft.target {
            DraftTarget::Paragraph if text.is_empty() => return Err(NotesError::EmptyNote),
            DraftTarget::Paragraph => NoteTarget::Paragraph,
            DraftTarget::Passage {
                side,
                span,
                quote,
                color,
            } => {
                let anchor = TextAnchor { side, span, quote };
                let current = inner
                    .side_text(&document, &block, side)
                    .await?
                    .ok_or(NotesError::InvalidSelection)?;
                let span = reanchor(&anchor, &current)
                    .span()
                    .ok_or(NotesError::InvalidSelection)?;
                NoteTarget::Passage {
                    anchor: TextAnchor { span, ..anchor },
                    color,
                }
            }
        };
        let note = inner.services.notes.save_note(&NewNote {
            document_id,
            block: BlockAddress {
                section: block.section,
                order: block.order,
            },
            target,
            text,
            created_at: inner.services.clock.now(),
        })?;
        inner.view_of(&document, note, Some(&blocks)).await
    }

    pub async fn update_note(
        &self,
        document_id: DocumentId,
        note_id: NoteId,
        text: String,
        color: Option<HighlightColor>,
    ) -> Result<NoteView, NotesError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let existing = inner.owned_note(document_id, note_id)?;
        let text = text.trim().to_owned();
        if existing.target == NoteTarget::Paragraph && text.is_empty() {
            return Err(NotesError::EmptyNote);
        }
        let note =
            inner
                .services
                .notes
                .update_note(note_id, &text, color, inner.services.clock.now())?;
        inner.view_of(&document, note, None).await
    }

    pub async fn delete_note(
        &self,
        document_id: DocumentId,
        note_id: NoteId,
    ) -> Result<(), NotesError> {
        let inner = &self.inner;
        inner.services.documents.document(document_id)?;
        inner.owned_note(document_id, note_id)?;
        Ok(inner.services.notes.delete_note(note_id)?)
    }

    pub async fn document_notes(
        &self,
        document_id: DocumentId,
    ) -> Result<Vec<NoteView>, NotesError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let version = inner.services.source.extractor_version();
        let mut sections: HashMap<u32, Option<Vec<Block>>> = HashMap::new();
        let mut views = Vec::new();
        for note in inner.services.notes.notes(document_id)? {
            let section = note.block.section;
            if let std::collections::hash_map::Entry::Vacant(slot) = sections.entry(section) {
                slot.insert(inner.services.documents.section_blocks(
                    document_id,
                    section,
                    version,
                )?);
            }
            let blocks = sections.get(&section).and_then(Option::as_deref);
            views.push(inner.view_of(&document, note, blocks).await?);
        }
        Ok(views)
    }

    pub async fn section_notes(
        &self,
        document_id: DocumentId,
        section: u32,
    ) -> Result<Vec<NoteView>, NotesError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        if section >= document.section_count {
            return Err(AppError::SectionOutOfRange.into());
        }
        let blocks = inner.ensure_section(&document, section).await?;
        let mut views = Vec::new();
        for note in inner.services.notes.notes(document_id)? {
            if note.block.section == section {
                views.push(inner.view_of(&document, note, Some(&blocks)).await?);
            }
        }
        Ok(views)
    }
}

impl Inner {
    fn owned_note(&self, document_id: DocumentId, note_id: NoteId) -> Result<Note, NotesError> {
        self.services
            .notes
            .notes(document_id)?
            .into_iter()
            .find(|note| note.id == note_id)
            .ok_or(NotesError::NoteNotFound)
    }

    async fn side_text(
        &self,
        document: &DocumentRecord,
        block: &Block,
        side: TextSide,
    ) -> Result<Option<String>, AppError> {
        Ok(match side {
            TextSide::Original => Some(block.text.clone()),
            TextSide::Translation => match self.display_for(document, block).await?.display {
                Display::Translated { text, .. }
                | Display::UserEdit { text }
                | Display::Stale { text, .. } => Some(text),
                Display::Source => None,
            },
        })
    }

    async fn view_of(
        &self,
        document: &DocumentRecord,
        note: Note,
        blocks: Option<&[Block]>,
    ) -> Result<NoteView, NotesError> {
        let block = match blocks {
            Some(blocks) => blocks
                .iter()
                .find(|block| block.order == note.block.order)
                .cloned(),
            None => self
                .services
                .documents
                .section_blocks(
                    document.id,
                    note.block.section,
                    self.services.source.extractor_version(),
                )?
                .and_then(|blocks| {
                    blocks
                        .into_iter()
                        .find(|block| block.order == note.block.order)
                }),
        };
        let Some(block) = block else {
            let placement = match note.target {
                NoteTarget::Paragraph => Placement::Paragraph,
                NoteTarget::Passage { .. } => Placement::Orphaned,
            };
            return Ok(NoteView {
                note,
                block_id: None,
                placement,
                excerpt: None,
            });
        };
        let shown = self
            .side_text(document, &block, TextSide::Translation)
            .await?;
        let placement = match &note.target {
            NoteTarget::Paragraph => Placement::Paragraph,
            NoteTarget::Passage { anchor, .. } => {
                let current = match anchor.side {
                    TextSide::Original => Some(block.text.clone()),
                    TextSide::Translation => shown.clone(),
                };
                match current.map(|text| reanchor(anchor, &text)) {
                    Some(Anchoring::Exact(span)) => Placement::Anchored {
                        side: anchor.side,
                        span,
                        moved: false,
                    },
                    Some(Anchoring::Moved(span)) => Placement::Anchored {
                        side: anchor.side,
                        span,
                        moved: true,
                    },
                    Some(Anchoring::Orphaned) | None => Placement::Orphaned,
                }
            }
        };
        let paragraph = shown.unwrap_or_else(|| block.text.clone());
        Ok(NoteView {
            note,
            block_id: Some(block.id),
            placement,
            excerpt: Some(excerpt(&paragraph, NOTE_EXCERPT_CHARS)),
        })
    }
}
