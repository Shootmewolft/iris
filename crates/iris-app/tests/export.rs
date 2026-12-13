#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use iris_app::AppError;
use iris_app::export::{ExportDocumentError, ExportSummary, FIGURE_EXPORT_WIDTH_PX};
use iris_app::notes::{DraftTarget, NoteDraft};
use iris_domain::book::{
    BookBlock, BookIr, ExportFormat, ExportImage, ExportLayout, ExportOptions, ExportRange,
    MissingTranslation,
};
use iris_domain::document::{BlockKind, Rect};
use iris_domain::engine::EngineKind;
use iris_domain::events::DomainEvent;
use iris_domain::language::LanguageCode;
use iris_domain::library::{BlockId, DocumentId, ExtractedBlock};
use iris_domain::notes::{HighlightColor, Span, TextSide};
use iris_domain::ports::{
    BlockTranslation, DocumentWriter, ExportError, Exporter, StoreError, TranslationEngine,
    WriteError,
};
use iris_domain::table::{TableCell, TableGrid};
use support::{
    Harness, ScriptedEngine, caption, code, figure, heading, lang, paragraph, region_png, spanish,
    spanish_of, table,
};

const TITLE: &str = "Storage engines";
const FIRST: &str = "A storage engine keeps data on disk and answers queries quickly, even when the machine restarts unexpectedly.";
const SECOND: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const SNIPPET: &str = "db_set 42 '{\"name\":\"London\"}'";
const EDITED: &str = "Un motor de almacenamiento guarda los datos en disco, corregido a mano.";
const CAPTION: &str =
    "Figure 1: the log grows at the end of the file and is compacted in the background.";
const SAMPLED_SECTIONS: u32 = 3;
const UNREAD_SECTIONS: u32 = 2;
const OUTPUT: &str = "/exports/storage.epub";
const FIGURE_RECT: Rect = Rect {
    x: 10.0,
    y: 20.0,
    width: 300.0,
    height: 150.0,
};

struct Recorded {
    book: BookIr,
    format: ExportFormat,
    layout: ExportLayout,
    output: PathBuf,
}

#[derive(Default)]
struct RecordingExporter {
    calls: Mutex<Vec<Recorded>>,
    fails: bool,
}

impl RecordingExporter {
    fn failing() -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            fails: true,
        }
    }

    fn only_call(&self) -> Recorded {
        let mut calls = self.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        calls.remove(0)
    }
}

impl Exporter for RecordingExporter {
    fn export(
        &self,
        book: &BookIr,
        format: ExportFormat,
        layout: ExportLayout,
        output: &Path,
    ) -> Result<(), ExportError> {
        self.calls.lock().unwrap().push(Recorded {
            book: book.clone(),
            format,
            layout,
            output: output.to_path_buf(),
        });
        if self.fails {
            return Err(ExportError::Write);
        }
        Ok(())
    }
}

fn book() -> Vec<Vec<ExtractedBlock>> {
    vec![
        vec![heading(TITLE), paragraph(FIRST), code(SNIPPET)],
        vec![paragraph(SECOND)],
    ]
}

fn flat_blocks(book: &BookIr) -> Vec<BookBlock> {
    book.chapters
        .iter()
        .flat_map(|chapter| {
            chapter
                .title
                .iter()
                .map(|title| {
                    let block = BookBlock::new(BlockKind::Heading, title.text.clone());
                    match &title.original {
                        Some(original) => block.with_original(original.clone()),
                        None => block,
                    }
                })
                .chain(chapter.blocks.iter().cloned())
                .collect::<Vec<_>>()
        })
        .collect()
}

async fn open(harness: &Harness) -> DocumentId {
    harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap()
        .id
}

async fn translate_first_section(harness: &mut Harness, document_id: DocumentId) {
    let engine = Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        spanish,
    ));
    let id = engine.descriptor().id.clone();
    harness.iris.set_engines(vec![engine], id).await;
    harness.iris.open_section(document_id, 0).await.unwrap();
    for _ in 0..2 {
        harness
            .next_event(|event| matches!(event, DomainEvent::BlockTranslated { .. }))
            .await;
    }
}

const WHOLE_BOOK: ExportOptions = ExportOptions {
    format: ExportFormat::Epub,
    layout: ExportLayout::Bilingual,
    range: ExportRange::WholeBook,
    include_notes: false,
    missing: MissingTranslation::KeepOriginalMarked,
};
const NOTE: &str = "Compare with the B-tree chapter.";
const HIGHLIGHT_NOTE: &str = "Key idea.";
const HIGHLIGHT_QUOTE: &str = "storage engine";

async fn export(
    harness: &Harness,
    document_id: DocumentId,
    exporter: &Arc<RecordingExporter>,
) -> Result<ExportSummary, ExportDocumentError> {
    export_with(harness, document_id, exporter, WHOLE_BOOK).await
}

async fn export_with(
    harness: &Harness,
    document_id: DocumentId,
    exporter: &Arc<RecordingExporter>,
    options: ExportOptions,
) -> Result<ExportSummary, ExportDocumentError> {
    harness
        .iris
        .export_document(
            document_id,
            options,
            PathBuf::from(OUTPUT),
            exporter.clone(),
        )
        .await
}

async fn first_section_ids(harness: &Harness, document_id: DocumentId) -> Vec<BlockId> {
    let view = harness.iris.open_section(document_id, 0).await.unwrap();
    view.blocks.iter().map(|block| block.block.id).collect()
}

async fn annotate_first_paragraph(harness: &Harness, document_id: DocumentId) {
    let paragraph_id = first_section_ids(harness, document_id).await[1];
    harness
        .iris
        .add_note(
            document_id,
            NoteDraft {
                section: 0,
                block_id: paragraph_id,
                target: DraftTarget::Paragraph,
                text: NOTE.to_owned(),
            },
        )
        .await
        .unwrap();
    harness
        .iris
        .add_note(
            document_id,
            NoteDraft {
                section: 0,
                block_id: paragraph_id,
                target: DraftTarget::Passage {
                    side: TextSide::Original,
                    span: Span { start: 2, end: 16 },
                    quote: HIGHLIGHT_QUOTE.to_owned(),
                    color: HighlightColor::Violet,
                },
                text: HIGHLIGHT_NOTE.to_owned(),
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn export_limits_the_book_to_the_chosen_sections() {
    let mut harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    translate_first_section(&mut harness, document_id).await;
    let exporter = Arc::new(RecordingExporter::default());
    let options = ExportOptions {
        range: ExportRange::Sections { first: 1, last: 1 },
        ..WHOLE_BOOK
    };
    let summary = export_with(&harness, document_id, &exporter, options)
        .await
        .unwrap();
    assert_eq!(
        flat_blocks(&exporter.only_call().book),
        vec![
            BookBlock::new(BlockKind::Paragraph, SECOND)
                .with_original(SECOND)
                .marked_untranslated()
        ]
    );
    assert_eq!(
        summary,
        ExportSummary {
            blocks: 1,
            untranslated: 1
        }
    );
}

#[tokio::test]
async fn export_rejects_a_range_outside_the_document() {
    let harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    let exporter = Arc::new(RecordingExporter::default());
    let options = ExportOptions {
        range: ExportRange::Sections { first: 1, last: 2 },
        ..WHOLE_BOOK
    };
    assert_eq!(
        export_with(&harness, document_id, &exporter, options).await,
        Err(ExportDocumentError::App(AppError::SectionOutOfRange))
    );
    assert!(exporter.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn missing_translations_kept_in_the_original_are_marked() {
    let mut harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    translate_first_section(&mut harness, document_id).await;
    let exporter = Arc::new(RecordingExporter::default());
    export(&harness, document_id, &exporter).await.unwrap();
    let marked: Vec<bool> = flat_blocks(&exporter.only_call().book)
        .iter()
        .map(|block| block.untranslated)
        .collect();
    assert_eq!(marked, vec![false, false, false, true]);
}

#[tokio::test]
async fn missing_translations_can_be_omitted() {
    let mut harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    translate_first_section(&mut harness, document_id).await;
    let exporter = Arc::new(RecordingExporter::default());
    let options = ExportOptions {
        missing: MissingTranslation::Omit,
        ..WHOLE_BOOK
    };
    let summary = export_with(&harness, document_id, &exporter, options)
        .await
        .unwrap();
    assert_eq!(
        flat_blocks(&exporter.only_call().book),
        vec![
            BookBlock::new(BlockKind::Heading, spanish_of(TITLE)).with_original(TITLE),
            BookBlock::new(BlockKind::Paragraph, spanish_of(FIRST)).with_original(FIRST),
            BookBlock::new(BlockKind::Code, SNIPPET).with_original(SNIPPET),
        ]
    );
    assert_eq!(
        summary,
        ExportSummary {
            blocks: 3,
            untranslated: 0
        }
    );
}

#[tokio::test]
async fn included_notes_and_highlights_follow_their_paragraph() {
    let harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    annotate_first_paragraph(&harness, document_id).await;
    let exporter = Arc::new(RecordingExporter::default());
    let options = ExportOptions {
        include_notes: true,
        ..WHOLE_BOOK
    };
    export_with(&harness, document_id, &exporter, options)
        .await
        .unwrap();
    let blocks = flat_blocks(&exporter.only_call().book);
    assert_eq!(
        blocks[2..5].to_vec(),
        vec![
            BookBlock::new(BlockKind::Footnote, NOTE),
            BookBlock::new(BlockKind::Quote, HIGHLIGHT_QUOTE),
            BookBlock::new(BlockKind::Footnote, HIGHLIGHT_NOTE),
        ]
    );
    assert_eq!(blocks.len(), 7);
}

#[tokio::test]
async fn notes_are_left_out_unless_included() {
    let harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    annotate_first_paragraph(&harness, document_id).await;
    let exporter = Arc::new(RecordingExporter::default());
    export(&harness, document_id, &exporter).await.unwrap();
    assert_eq!(flat_blocks(&exporter.only_call().book).len(), 4);
}

#[tokio::test]
async fn export_builds_the_book_from_every_section_with_current_displays() {
    let mut harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    translate_first_section(&mut harness, document_id).await;
    let exporter = Arc::new(RecordingExporter::default());
    let summary = export(&harness, document_id, &exporter).await.unwrap();
    let recorded = exporter.only_call();
    assert_eq!(recorded.format, ExportFormat::Epub);
    assert_eq!(recorded.layout, ExportLayout::Bilingual);
    assert_eq!(recorded.output, PathBuf::from(OUTPUT));
    assert_eq!(recorded.book.title, "Fake book");
    assert_eq!(recorded.book.source_lang, lang("en"));
    assert_eq!(recorded.book.target_lang, lang("es"));
    assert_eq!(
        flat_blocks(&recorded.book),
        vec![
            BookBlock::new(BlockKind::Heading, spanish_of(TITLE)).with_original(TITLE),
            BookBlock::new(BlockKind::Paragraph, spanish_of(FIRST)).with_original(FIRST),
            BookBlock::new(BlockKind::Code, SNIPPET).with_original(SNIPPET),
            BookBlock::new(BlockKind::Paragraph, SECOND)
                .with_original(SECOND)
                .marked_untranslated(),
        ]
    );
    assert_eq!(
        summary,
        ExportSummary {
            blocks: 4,
            untranslated: 1
        }
    );
}

fn long_book() -> Vec<Vec<ExtractedBlock>> {
    (0..UNREAD_SECTIONS + SAMPLED_SECTIONS)
        .map(|_| vec![paragraph(SECOND)])
        .collect()
}

#[tokio::test]
async fn export_extracts_unread_sections_without_translating_them() {
    let mut harness = Harness::new(long_book(), 0);
    let document_id = open(&harness).await;
    harness.drain().await;
    let extractions_before = harness.source.extractions.load(Ordering::SeqCst);
    let exporter = Arc::new(RecordingExporter::default());
    let summary = export(&harness, document_id, &exporter).await.unwrap();
    assert_eq!(
        harness.source.extractions.load(Ordering::SeqCst),
        extractions_before + UNREAD_SECTIONS as usize
    );
    assert_eq!(
        summary,
        ExportSummary {
            blocks: UNREAD_SECTIONS + SAMPLED_SECTIONS,
            untranslated: UNREAD_SECTIONS + SAMPLED_SECTIONS
        }
    );
    assert_eq!(harness.store.translation_count(), 0);
    assert!(harness.drain().await.is_empty());
    export(&harness, document_id, &exporter).await.unwrap();
    assert_eq!(
        harness.source.extractions.load(Ordering::SeqCst),
        extractions_before + UNREAD_SECTIONS as usize
    );
}

#[tokio::test]
async fn user_edits_win_in_the_export() {
    let mut harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    translate_first_section(&mut harness, document_id).await;
    let view = harness.iris.open_section(document_id, 0).await.unwrap();
    harness
        .iris
        .edit_block(document_id, 0, view.blocks[1].block.id, EDITED.to_owned())
        .await
        .unwrap();
    let exporter = Arc::new(RecordingExporter::default());
    export(&harness, document_id, &exporter).await.unwrap();
    let blocks = flat_blocks(&exporter.only_call().book);
    assert_eq!(
        blocks[1],
        BookBlock::new(BlockKind::Paragraph, EDITED).with_original(FIRST)
    );
}

fn grid() -> TableGrid {
    TableGrid {
        header_rows: 1,
        rows: vec![
            vec![TableCell {
                text: "Design".to_owned(),
            }],
            vec![TableCell {
                text: "410".to_owned(),
            }],
        ],
    }
}

#[tokio::test]
async fn tables_are_exported_as_grid_json() {
    let harness = Harness::new(vec![vec![table(&grid())]], 0);
    let document_id = open(&harness).await;
    let exporter = Arc::new(RecordingExporter::default());
    let summary = export(&harness, document_id, &exporter).await.unwrap();
    let blocks = flat_blocks(&exporter.only_call().book);
    assert_eq!(
        blocks,
        vec![
            BookBlock::new(BlockKind::Table, grid().to_json())
                .with_original(grid().to_json())
                .marked_untranslated()
        ]
    );
    assert_eq!(summary.untranslated, 1);
}

#[tokio::test]
async fn figures_carry_their_cropped_image_when_available() {
    let harness = Harness::with_regions(vec![vec![figure(Some(FIGURE_RECT)), caption(CAPTION)]], 0);
    let document_id = open(&harness).await;
    let exporter = Arc::new(RecordingExporter::default());
    export(&harness, document_id, &exporter).await.unwrap();
    let blocks = flat_blocks(&exporter.only_call().book);
    assert_eq!(
        blocks[0],
        BookBlock::new(BlockKind::Figure, "")
            .with_original("")
            .with_image(ExportImage {
                png: region_png(0, FIGURE_RECT),
                width_px: FIGURE_EXPORT_WIDTH_PX,
                height_px: FIGURE_EXPORT_WIDTH_PX / 2,
            })
    );
    assert_eq!(
        blocks[1],
        BookBlock::new(BlockKind::Caption, CAPTION)
            .with_original(CAPTION)
            .marked_untranslated()
    );
}

#[tokio::test]
async fn figures_without_an_image_or_text_are_left_out() {
    let harness = Harness::new(vec![vec![figure(Some(FIGURE_RECT)), caption(CAPTION)]], 0);
    let document_id = open(&harness).await;
    let exporter = Arc::new(RecordingExporter::default());
    let summary = export(&harness, document_id, &exporter).await.unwrap();
    let blocks = flat_blocks(&exporter.only_call().book);
    assert_eq!(
        blocks,
        vec![
            BookBlock::new(BlockKind::Caption, CAPTION)
                .with_original(CAPTION)
                .marked_untranslated()
        ]
    );
    assert_eq!(summary.blocks, 1);
}

#[tokio::test]
async fn exporter_failure_is_reported() {
    let harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    let exporter = Arc::new(RecordingExporter::failing());
    let result = export(&harness, document_id, &exporter).await;
    assert_eq!(result, Err(ExportDocumentError::Export(ExportError::Write)));
}

#[tokio::test]
async fn exporting_an_unknown_document_fails() {
    let harness = Harness::new(book(), 0);
    let exporter = Arc::new(RecordingExporter::default());
    let result = export(&harness, DocumentId(404), &exporter).await;
    assert_eq!(
        result,
        Err(ExportDocumentError::App(AppError::Store(
            StoreError::NotFound
        )))
    );
    assert!(exporter.calls.lock().unwrap().is_empty());
}

const COPY_OUTPUT: &str = "/exports/storage.es.docx";

struct WriteCall {
    source: PathBuf,
    output: PathBuf,
    target: LanguageCode,
    translations: Vec<BlockTranslation>,
}

#[derive(Default)]
struct RecordingWriter {
    calls: Mutex<Vec<WriteCall>>,
    fails: bool,
}

impl DocumentWriter for RecordingWriter {
    fn can_write(&self, _path: &Path) -> bool {
        true
    }

    fn write_translated(
        &self,
        source: &Path,
        output: &Path,
        target: &LanguageCode,
        translations: &[BlockTranslation],
    ) -> Result<(), WriteError> {
        self.calls.lock().unwrap().push(WriteCall {
            source: source.to_path_buf(),
            output: output.to_path_buf(),
            target: target.clone(),
            translations: translations.to_vec(),
        });
        if self.fails {
            return Err(WriteError::Output);
        }
        Ok(())
    }
}

async fn save_copy(
    harness: &Harness,
    document_id: DocumentId,
    writer: &Arc<RecordingWriter>,
) -> Result<ExportSummary, ExportDocumentError> {
    harness
        .iris
        .save_translated_copy(document_id, PathBuf::from(COPY_OUTPUT), writer.clone())
        .await
}

fn translation(section: u32, order: u32, text: Option<String>) -> BlockTranslation {
    BlockTranslation {
        section,
        order,
        text,
    }
}

#[tokio::test]
async fn translated_copy_passes_current_displays_by_block_position() {
    let mut harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    translate_first_section(&mut harness, document_id).await;
    let view = harness.iris.open_section(document_id, 0).await.unwrap();
    harness
        .iris
        .edit_block(document_id, 0, view.blocks[1].block.id, EDITED.to_owned())
        .await
        .unwrap();
    let writer = Arc::new(RecordingWriter::default());
    let summary = save_copy(&harness, document_id, &writer).await.unwrap();
    let call = writer.calls.lock().unwrap().remove(0);
    assert_eq!(call.source, Harness::path());
    assert_eq!(call.output, PathBuf::from(COPY_OUTPUT));
    assert_eq!(call.target, lang("es"));
    assert_eq!(
        call.translations,
        vec![
            translation(0, 0, Some(spanish_of(TITLE))),
            translation(0, 1, Some(EDITED.to_owned())),
            translation(0, 2, None),
            translation(1, 0, None),
        ]
    );
    assert_eq!(
        summary,
        ExportSummary {
            blocks: 4,
            untranslated: 1
        }
    );
}

#[tokio::test]
async fn translated_copy_extracts_unread_sections_without_translating_them() {
    let mut harness = Harness::new(long_book(), 0);
    let document_id = open(&harness).await;
    harness.drain().await;
    let extractions_before = harness.source.extractions.load(Ordering::SeqCst);
    let writer = Arc::new(RecordingWriter::default());
    let summary = save_copy(&harness, document_id, &writer).await.unwrap();
    assert_eq!(
        harness.source.extractions.load(Ordering::SeqCst),
        extractions_before + UNREAD_SECTIONS as usize
    );
    assert_eq!(summary.untranslated, UNREAD_SECTIONS + SAMPLED_SECTIONS);
    assert_eq!(harness.store.translation_count(), 0);
    assert!(harness.drain().await.is_empty());
}

#[tokio::test]
async fn translated_copy_writer_failure_is_reported() {
    let harness = Harness::new(book(), 0);
    let document_id = open(&harness).await;
    let writer = Arc::new(RecordingWriter {
        calls: Mutex::new(Vec::new()),
        fails: true,
    });
    let result = save_copy(&harness, document_id, &writer).await;
    assert_eq!(result, Err(ExportDocumentError::Write(WriteError::Output)));
}
