use iris_domain::library::{BlockId, DocumentId};
use tauri::State;

use crate::dto::{BlockDto, BlockRegionDto, DocumentOverviewDto, PageImageDto, SectionDto};
use crate::dto_study::RetranslationDto;
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn section_get(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
) -> CommandResult<SectionDto> {
    Ok((&state
        .iris
        .open_section(DocumentId(document_id), section)
        .await?)
        .into())
}

#[tauri::command]
pub async fn section_render(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    width_px: u32,
) -> CommandResult<PageImageDto> {
    Ok((&state
        .iris
        .render_section(DocumentId(document_id), section, width_px)
        .await?)
        .into())
}

#[tauri::command]
pub async fn section_regions(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
) -> CommandResult<Vec<BlockRegionDto>> {
    Ok(state
        .iris
        .page_regions(DocumentId(document_id), section)
        .await?
        .iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn block_retranslate(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    block_id: i64,
) -> CommandResult<()> {
    Ok(state
        .iris
        .retranslate(DocumentId(document_id), section, BlockId(block_id))
        .await?)
}

#[tauri::command]
pub async fn block_translate_basic(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    block_id: i64,
) -> CommandResult<()> {
    Ok(state
        .iris
        .translate_with_basic(DocumentId(document_id), section, BlockId(block_id))
        .await?)
}

#[tauri::command]
pub async fn block_edit(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    block_id: i64,
    text: String,
) -> CommandResult<BlockDto> {
    Ok((&state
        .iris
        .edit_block(DocumentId(document_id), section, BlockId(block_id), text)
        .await?)
        .into())
}

#[tauri::command]
pub async fn document_overview(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<DocumentOverviewDto> {
    Ok((&state
        .iris
        .document_overview(DocumentId(document_id))
        .await?)
        .into())
}

#[tauri::command]
pub async fn block_retranslate_with_instruction(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    block_id: i64,
    instruction: String,
) -> CommandResult<RetranslationDto> {
    Ok(state
        .iris
        .retranslate_with_instruction(
            DocumentId(document_id),
            section,
            BlockId(block_id),
            instruction,
        )
        .await?
        .into())
}

#[tauri::command]
pub async fn block_revert_edit(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    block_id: i64,
) -> CommandResult<BlockDto> {
    Ok((&state
        .iris
        .revert_edit(DocumentId(document_id), section, BlockId(block_id))
        .await?)
        .into())
}

#[tauri::command]
pub async fn figure_render(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
    block_id: i64,
    width_px: u32,
) -> CommandResult<PageImageDto> {
    Ok((&state
        .iris
        .figure_image(
            DocumentId(document_id),
            section,
            BlockId(block_id),
            width_px,
        )
        .await?)
        .into())
}

#[tauri::command]
pub async fn chapter_translate(
    state: State<'_, AppState>,
    document_id: i64,
    first_section: u32,
    last_section: u32,
) -> CommandResult<u32> {
    Ok(state
        .iris
        .translate_sections(DocumentId(document_id), first_section, last_section)
        .await?)
}
