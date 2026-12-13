#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use iris_app::{AppError, BlockState};
use iris_domain::document::Rect;
use iris_domain::engine::{EngineKind, Tier};
use iris_domain::events::{DomainEvent, FailureReason};
use iris_domain::library::{
    BlockId, DocumentId, ExtractedBlock, MAX_RENDER_WIDTH_PX, MIN_RENDER_WIDTH_PX,
};
use iris_domain::ports::{
    EngineError, RequestKind, SourceError, TranslateRequest, TranslationEngine,
};
use iris_domain::table::{
    CellId, TableCell, TableGrid, apply_cell_translations, table_request_text, translatable_cells,
};
use iris_domain::translation::Display;
use support::{
    Harness, ScriptedEngine, caption, embedded_png, figure, paragraph, region_png, spanish_of,
    table,
};

const CAPTION: &str = "Table 1: write throughput of each storage design measured on the same disk.";
const LATER_CAPTION: &str =
    "Table 2: write throughput measured after compaction finished on the disk.";
const INTRO: &str = "Every write is appended to the end of a log file, which makes writes fast and recovery simple after a crash.";
const WRONG_SHAPE: &str = "{\"r9c9\": \"Fila inventada\"}";
const SPANISH_CELLS: [(&str, &str); 4] = [
    ("Design", "Diseño"),
    ("Writes per second", "Escrituras por segundo"),
    ("Plain log", "Registro simple"),
    ("Balanced tree", "Árbol equilibrado"),
];
const FIGURE_RECT: Rect = Rect {
    x: 72.0,
    y: 144.0,
    width: 300.0,
    height: 200.0,
};
const FIGURE_WIDTH_PX: u32 = 800;

fn benchmark() -> TableGrid {
    let row = |cells: [&str; 2]| {
        cells
            .iter()
            .map(|text| TableCell {
                text: (*text).to_owned(),
            })
            .collect()
    };
    TableGrid {
        header_rows: 1,
        rows: vec![
            row(["Design", "Writes per second"]),
            row(["Plain log", "410"]),
            row(["Balanced tree", "145"]),
        ],
    }
}

fn cell_spanish(text: &str) -> Option<&'static str> {
    SPANISH_CELLS
        .iter()
        .find(|(english, _)| *english == text)
        .map(|(_, spanish)| *spanish)
}

fn spanish_cells() -> Vec<(CellId, String)> {
    translatable_cells(&benchmark())
        .into_iter()
        .map(|(id, text)| (id, cell_spanish(&text).unwrap().to_owned()))
        .collect()
}

fn spanish_table_response() -> String {
    let entries: Vec<String> = spanish_cells()
        .into_iter()
        .map(|(id, text)| format!("\"{}\": \"{text}\"", id.label()))
        .collect();
    format!("{{{}}}", entries.join(", "))
}

fn spanish_grid_json() -> String {
    apply_cell_translations(&benchmark(), spanish_cells())
        .unwrap()
        .to_json()
}

fn paragraph_reply(request: &TranslateRequest) -> String {
    cell_spanish(&request.text).map_or_else(|| spanish_of(&request.text), str::to_owned)
}

fn tables_answered(request: &TranslateRequest) -> Result<String, EngineError> {
    Ok(match request.kind {
        RequestKind::TableJson => spanish_table_response(),
        RequestKind::Paragraph => paragraph_reply(request),
    })
}

fn tables_misshaped(request: &TranslateRequest) -> Result<String, EngineError> {
    Ok(match request.kind {
        RequestKind::TableJson => WRONG_SHAPE.to_owned(),
        RequestKind::Paragraph => paragraph_reply(request),
    })
}

fn language_model(
    respond: impl Fn(&TranslateRequest) -> Result<String, EngineError> + Send + Sync + 'static,
) -> Arc<ScriptedEngine> {
    Arc::new(ScriptedEngine::new(
        "external:lmstudio:hy",
        EngineKind::External,
        None,
        respond,
    ))
}

async fn with_engine(harness: &Harness, engine: Arc<ScriptedEngine>) {
    let id = engine.descriptor().id.clone();
    harness.iris.set_engines(vec![engine], id).await;
}

async fn open_first_section(harness: &Harness) -> (DocumentId, Vec<BlockId>) {
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    (
        document.id,
        view.blocks.iter().map(|block| block.block.id).collect(),
    )
}

async fn translation_of(harness: &mut Harness, block_id: BlockId) -> String {
    let event = harness
        .next_event(|event| {
            matches!(event, DomainEvent::BlockTranslated { block_id: id, .. } if *id == block_id)
        })
        .await;
    match event {
        DomainEvent::BlockTranslated {
            display: Display::Translated { text, .. },
            ..
        } => text,
        other => panic!("unexpected event {other:?}"),
    }
}

fn table_requests(engine: &ScriptedEngine) -> Vec<TranslateRequest> {
    engine
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| request.kind == RequestKind::TableJson)
        .cloned()
        .collect()
}

fn cell_requests(engine: &ScriptedEngine) -> Vec<String> {
    engine
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| cell_spanish(&request.text).is_some())
        .map(|request| {
            assert_eq!(request.kind, RequestKind::Paragraph);
            request.text.clone()
        })
        .collect()
}

fn english_cells() -> Vec<String> {
    translatable_cells(&benchmark())
        .into_iter()
        .map(|(_, text)| text)
        .collect()
}

fn captioned_table() -> Vec<Vec<ExtractedBlock>> {
    vec![vec![caption(CAPTION), table(&benchmark())]]
}

#[tokio::test]
async fn table_goes_whole_in_one_request_with_its_caption_as_context() {
    let mut harness = Harness::new(captioned_table(), 0);
    let engine = language_model(tables_answered);
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[0]).await;
    let stored = translation_of(&mut harness, blocks[1]).await;
    let requests = table_requests(&engine);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].text, table_request_text(&benchmark()));
    assert_eq!(requests[0].context, Some(spanish_of(CAPTION)));
    assert!(cell_requests(&engine).is_empty());
    assert_eq!(stored, spanish_grid_json());
    let grid = TableGrid::from_json(&stored).unwrap();
    assert_eq!(grid.rows[1][1].text, "410");
    assert_eq!(grid.rows[2][0].text, "Árbol equilibrado");
}

#[tokio::test]
async fn translated_grid_json_is_stored_and_shown_when_the_section_reopens() {
    let mut harness = Harness::new(captioned_table(), 0);
    with_engine(&harness, language_model(tables_answered)).await;
    let (document_id, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[1]).await;
    let view = harness.iris.open_section(document_id, 0).await.unwrap();
    assert_eq!(view.blocks[1].state, BlockState::Done);
    assert!(matches!(
        &view.blocks[1].display,
        Display::Translated { text, .. } if *text == spanish_grid_json()
    ));
}

#[tokio::test]
async fn caption_right_after_the_table_is_used_as_context() {
    let mut harness = Harness::new(vec![vec![table(&benchmark()), caption(LATER_CAPTION)]], 0);
    let engine = language_model(tables_answered);
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[0]).await;
    assert_eq!(
        table_requests(&engine)[0].context,
        Some(LATER_CAPTION.to_owned())
    );
}

#[tokio::test]
async fn table_without_an_adjacent_caption_gets_no_context() {
    let mut harness = Harness::new(vec![vec![paragraph(INTRO), table(&benchmark())]], 0);
    let engine = language_model(tables_answered);
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[0]).await;
    translation_of(&mut harness, blocks[1]).await;
    assert_eq!(table_requests(&engine)[0].context, None);
}

#[tokio::test]
async fn shape_mismatch_is_retried_once_then_translated_cell_by_cell() {
    let mut harness = Harness::new(captioned_table(), 0);
    let engine = language_model(tables_misshaped);
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    let stored = translation_of(&mut harness, blocks[1]).await;
    assert_eq!(table_requests(&engine).len(), 2);
    assert_eq!(cell_requests(&engine), english_cells());
    assert_eq!(stored, spanish_grid_json());
}

#[tokio::test]
async fn shape_fixed_on_the_retry_is_accepted() {
    let mut harness = Harness::new(captioned_table(), 0);
    let tables = Arc::new(AtomicUsize::new(0));
    let counter = tables.clone();
    let engine = language_model(move |request| {
        if request.kind == RequestKind::TableJson && counter.fetch_add(1, Ordering::SeqCst) == 0 {
            return Ok(WRONG_SHAPE.to_owned());
        }
        tables_answered(request)
    });
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    let stored = translation_of(&mut harness, blocks[1]).await;
    assert_eq!(table_requests(&engine).len(), 2);
    assert!(cell_requests(&engine).is_empty());
    assert_eq!(stored, spanish_grid_json());
}

#[tokio::test]
async fn basic_engines_translate_tables_cell_by_cell_directly() {
    let mut harness = Harness::new(captioned_table(), 0);
    let engine = Arc::new(ScriptedEngine::new(
        "iris:opus-mt-en-es",
        EngineKind::Basic,
        Some(Tier::Basic),
        tables_answered,
    ));
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    let stored = translation_of(&mut harness, blocks[1]).await;
    assert!(table_requests(&engine).is_empty());
    assert_eq!(cell_requests(&engine), english_cells());
    assert_eq!(stored, spanish_grid_json());
}

#[tokio::test]
async fn empty_cell_translation_fails_the_table_as_invalid_output() {
    let mut harness = Harness::new(captioned_table(), 0);
    let engine = language_model(|request| {
        Ok(match request.kind {
            RequestKind::TableJson => WRONG_SHAPE.to_owned(),
            RequestKind::Paragraph if cell_spanish(&request.text).is_some() => String::new(),
            RequestKind::Paragraph => spanish_of(&request.text),
        })
    });
    with_engine(&harness, engine).await;
    let (_, blocks) = open_first_section(&harness).await;
    let table_id = blocks[1];
    let event = harness
        .next_event(|event| {
            matches!(event, DomainEvent::BlockFailed { block_id, .. } if *block_id == table_id)
        })
        .await;
    assert!(matches!(
        event,
        DomainEvent::BlockFailed {
            reason: FailureReason::InvalidOutput,
            ..
        }
    ));
}

#[tokio::test]
async fn retranslating_a_table_sends_it_whole_again() {
    let mut harness = Harness::new(captioned_table(), 0);
    let engine = language_model(tables_answered);
    with_engine(&harness, engine.clone()).await;
    let (document_id, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[1]).await;
    harness
        .iris
        .retranslate(document_id, 0, blocks[1])
        .await
        .unwrap();
    let stored = translation_of(&mut harness, blocks[1]).await;
    assert_eq!(table_requests(&engine).len(), 2);
    assert_eq!(stored, spanish_grid_json());
}

#[tokio::test]
async fn paragraph_right_after_a_table_is_translated_without_context() {
    let mut harness = Harness::new(
        vec![vec![
            paragraph(INTRO),
            table(&benchmark()),
            paragraph(CAPTION),
        ]],
        0,
    );
    let engine = language_model(tables_answered);
    with_engine(&harness, engine.clone()).await;
    let (_, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[2]).await;
    let last = engine
        .requests
        .lock()
        .unwrap()
        .iter()
        .find(|request| request.text == CAPTION)
        .cloned()
        .unwrap();
    assert_eq!(last.kind, RequestKind::Paragraph);
    assert_eq!(last.context, None);
}

fn figure_page() -> Vec<Vec<ExtractedBlock>> {
    vec![vec![
        figure(Some(FIGURE_RECT)),
        caption(CAPTION),
        figure(None),
    ]]
}

async fn open_figures(harness: &Harness) -> (DocumentId, Vec<BlockId>) {
    let document = harness
        .iris
        .open_document(Harness::path(), None)
        .await
        .unwrap();
    let view = harness.iris.open_section(document.id, 0).await.unwrap();
    (
        document.id,
        view.blocks.iter().map(|block| block.block.id).collect(),
    )
}

#[tokio::test]
async fn figure_image_crops_the_figure_region_of_its_page() {
    let harness = Harness::with_regions(figure_page(), 0);
    let (document_id, blocks) = open_figures(&harness).await;
    let image = harness
        .iris
        .figure_image(document_id, 0, blocks[0], FIGURE_WIDTH_PX)
        .await
        .unwrap();
    assert_eq!(image.png, region_png(0, FIGURE_RECT));
    assert_eq!(image.width_px, FIGURE_WIDTH_PX);
}

#[tokio::test]
async fn figure_image_width_is_clamped() {
    let harness = Harness::with_regions(figure_page(), 0);
    let (document_id, blocks) = open_figures(&harness).await;
    let narrow = harness
        .iris
        .figure_image(document_id, 0, blocks[0], 1)
        .await
        .unwrap();
    let wide = harness
        .iris
        .figure_image(document_id, 0, blocks[0], u32::MAX)
        .await
        .unwrap();
    assert_eq!(narrow.width_px, MIN_RENDER_WIDTH_PX);
    assert_eq!(wide.width_px, MAX_RENDER_WIDTH_PX);
}

#[tokio::test]
async fn figure_image_is_unavailable_when_the_source_cannot_crop_regions() {
    let harness = Harness::new(figure_page(), 0);
    let (document_id, blocks) = open_figures(&harness).await;
    let result = harness
        .iris
        .figure_image(document_id, 0, blocks[0], FIGURE_WIDTH_PX)
        .await;
    assert_eq!(
        result,
        Err(AppError::Source(SourceError::BackendUnavailable))
    );
}

#[tokio::test]
async fn figure_without_a_region_is_the_image_inside_the_document_by_its_order() {
    let harness = Harness::with_regions(figure_page(), 0);
    let (document_id, blocks) = open_figures(&harness).await;
    let image = harness
        .iris
        .figure_image(document_id, 0, blocks[2], FIGURE_WIDTH_PX)
        .await
        .unwrap();
    assert_eq!(image.png, embedded_png(0, 1));
}

#[tokio::test]
async fn figure_without_a_region_is_unavailable_when_the_document_has_no_images() {
    let harness = Harness::new(figure_page(), 0);
    let (document_id, blocks) = open_figures(&harness).await;
    let result = harness
        .iris
        .figure_image(document_id, 0, blocks[2], FIGURE_WIDTH_PX)
        .await;
    assert_eq!(
        result,
        Err(AppError::Source(SourceError::BackendUnavailable))
    );
}

#[tokio::test]
async fn figure_image_of_an_unknown_block_is_not_found() {
    let harness = Harness::with_regions(figure_page(), 0);
    let (document_id, _) = open_figures(&harness).await;
    let result = harness
        .iris
        .figure_image(document_id, 0, BlockId(9_999), FIGURE_WIDTH_PX)
        .await;
    assert_eq!(result, Err(AppError::BlockNotFound));
}

#[tokio::test]
async fn instructed_table_retranslation_keeps_the_grid_shape() {
    let mut harness = Harness::new(captioned_table(), 0);
    let engine = language_model(tables_answered);
    with_engine(&harness, engine.clone()).await;
    let (document, blocks) = open_first_section(&harness).await;
    translation_of(&mut harness, blocks[0]).await;
    translation_of(&mut harness, blocks[1]).await;
    engine.requests.lock().unwrap().clear();

    let proposal = harness
        .iris
        .retranslate_with_instruction(document, 0, blocks[1], "keep units".to_owned())
        .await
        .unwrap();

    assert_eq!(proposal.text, spanish_grid_json());
    let requests = table_requests(&engine);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].text, table_request_text(&benchmark()));
    assert_eq!(requests[0].instruction.as_deref(), Some("keep units"));
    assert_eq!(requests[0].context, Some(spanish_of(CAPTION)));
}
