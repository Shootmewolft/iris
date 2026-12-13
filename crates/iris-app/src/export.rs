use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use iris_domain::book::{
    BookBlock, BookIr, ExportImage, ExportOptions, MissingTranslation, chapters_from_blocks,
};
use iris_domain::document::BlockKind;
use iris_domain::library::{Block, DocumentId, DocumentRecord};
use iris_domain::notes::{BlockAddress, Note, NoteTarget};
use iris_domain::ports::{
    BlockTranslation, DocumentWriter, ExportError, Exporter, SourceError, StoreError, WriteError,
};
use iris_domain::translation::Display;
use thiserror::Error;

use crate::{AppError, Inner, Iris};

pub const FIGURE_EXPORT_WIDTH_PX: u32 = 1200;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExportDocumentError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error(transparent)]
    Export(#[from] ExportError),
    #[error(transparent)]
    Write(#[from] WriteError),
}

impl From<StoreError> for ExportDocumentError {
    fn from(error: StoreError) -> Self {
        Self::App(AppError::Store(error))
    }
}

impl From<SourceError> for ExportDocumentError {
    fn from(error: SourceError) -> Self {
        Self::App(AppError::Source(error))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportSummary {
    pub blocks: u32,
    pub untranslated: u32,
}

struct Rendered {
    block: Block,
    translation: Option<String>,
    translatable: bool,
}

impl Rendered {
    fn untranslated(&self) -> bool {
        self.translation.is_none() && self.translatable
    }
}

impl Iris {
    pub async fn export_document(
        &self,
        document_id: DocumentId,
        options: ExportOptions,
        output: PathBuf,
        exporter: Arc<dyn Exporter>,
    ) -> Result<ExportSummary, ExportDocumentError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let sections = options
            .range
            .sections(document.section_count)
            .ok_or(AppError::SectionOutOfRange)?;
        let rendered = inner.rendered_blocks(&document, sections).await?;
        let notes = if options.include_notes {
            notes_by_block(inner.services.notes.notes(document_id)?)
        } else {
            HashMap::new()
        };
        let mut untranslated: u32 = 0;
        let mut blocks = Vec::with_capacity(rendered.len());
        for item in rendered {
            let address = BlockAddress {
                section: item.block.section,
                order: item.block.order,
            };
            let missing = item.untranslated();
            let omitted = missing && options.missing == MissingTranslation::Omit;
            if !omitted && let Some(block) = inner.book_block(&document, item).await {
                untranslated += u32::from(missing);
                blocks.push(if missing {
                    block.marked_untranslated()
                } else {
                    block
                });
            }
            blocks.extend(notes.get(&address).into_iter().flatten().cloned());
        }
        let summary = ExportSummary {
            blocks: count(blocks.len()),
            untranslated,
        };
        let pair = inner.pair(&document);
        let book = BookIr {
            title: document_title(&document),
            author: None,
            source_lang: pair.source,
            target_lang: pair.target,
            chapters: chapters_from_blocks(blocks),
        };
        let ExportOptions { format, layout, .. } = options;
        tokio::task::spawn_blocking(move || exporter.export(&book, format, layout, &output))
            .await
            .map_err(|_| AppError::TaskFailed)??;
        Ok(summary)
    }

    pub async fn save_translated_copy(
        &self,
        document_id: DocumentId,
        output: PathBuf,
        writer: Arc<dyn DocumentWriter>,
    ) -> Result<ExportSummary, ExportDocumentError> {
        let inner = &self.inner;
        let document = inner.services.documents.document(document_id)?;
        let rendered = inner
            .rendered_blocks(&document, 0..document.section_count)
            .await?;
        let summary = ExportSummary {
            blocks: count(rendered.len()),
            untranslated: count_untranslated(&rendered),
        };
        let translations: Vec<BlockTranslation> = rendered
            .into_iter()
            .map(|item| BlockTranslation {
                section: item.block.section,
                order: item.block.order,
                text: item.translation,
            })
            .collect();
        let target = document.target_lang.clone();
        let source = document.path.clone();
        tokio::task::spawn_blocking(move || {
            writer.write_translated(&source, &output, &target, &translations)
        })
        .await
        .map_err(|_| AppError::TaskFailed)??;
        Ok(summary)
    }
}

impl Inner {
    async fn rendered_blocks(
        &self,
        document: &DocumentRecord,
        sections: Range<u32>,
    ) -> Result<Vec<Rendered>, AppError> {
        let mut rendered = Vec::new();
        for section in sections {
            for block in self.ensure_section(document, section).await? {
                let translation = match self.display_for(document, &block).await?.display {
                    Display::Translated { text, .. }
                    | Display::UserEdit { text }
                    | Display::Stale { text, .. } => Some(text),
                    Display::Source => None,
                };
                let translatable = self.translatable(&block);
                rendered.push(Rendered {
                    block,
                    translation,
                    translatable,
                });
            }
        }
        Ok(rendered)
    }

    async fn book_block(&self, document: &DocumentRecord, item: Rendered) -> Option<BookBlock> {
        let Rendered {
            block, translation, ..
        } = item;
        let text = translation.unwrap_or_else(|| block.text.clone());
        let book_block = BookBlock::new(block.kind, text).with_original(block.text.clone());
        if block.kind != BlockKind::Figure {
            return Some(book_block);
        }
        match self
            .region_image(document, &block, FIGURE_EXPORT_WIDTH_PX)
            .await
        {
            Ok(page) => Some(book_block.with_image(ExportImage {
                png: page.png,
                width_px: page.width_px,
                height_px: page.height_px,
            })),
            Err(_) if block.text.trim().is_empty() => None,
            Err(_) => Some(book_block),
        }
    }
}

fn count_untranslated(rendered: &[Rendered]) -> u32 {
    count(rendered.iter().filter(|item| item.untranslated()).count())
}

fn notes_by_block(notes: Vec<Note>) -> HashMap<BlockAddress, Vec<BookBlock>> {
    let mut sorted = notes;
    sorted.sort_by_key(|note| note.id);
    let mut by_block: HashMap<BlockAddress, Vec<BookBlock>> = HashMap::new();
    for note in sorted {
        let exported = by_block.entry(note.block).or_default();
        if let NoteTarget::Passage { anchor, .. } = &note.target {
            exported.push(BookBlock::new(BlockKind::Quote, anchor.quote.clone()));
        }
        if !note.text.trim().is_empty() {
            exported.push(BookBlock::new(BlockKind::Footnote, note.text.clone()));
        }
    }
    by_block
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn document_title(document: &DocumentRecord) -> String {
    document.title.clone().unwrap_or_else(|| {
        document
            .path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default()
    })
}
