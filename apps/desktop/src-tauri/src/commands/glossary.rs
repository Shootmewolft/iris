use iris_domain::library::DocumentId;
use tauri::State;

use crate::dto_study::{
    DocumentGlossaryDto, GlossaryChangeDto, GlossaryEntryDto, TermDraftDto, TermRefDto,
};
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn glossary_list(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<DocumentGlossaryDto> {
    Ok((&state.iris.glossary(DocumentId(document_id)).await?).into())
}

#[tauri::command]
pub async fn glossary_page(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
) -> CommandResult<Vec<GlossaryEntryDto>> {
    Ok(state
        .iris
        .page_glossary(DocumentId(document_id), section)
        .await?
        .iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn glossary_save_term(
    state: State<'_, AppState>,
    document_id: i64,
    draft: TermDraftDto,
) -> CommandResult<GlossaryChangeDto> {
    Ok(state
        .iris
        .save_glossary_term(DocumentId(document_id), draft.into())
        .await?
        .into())
}

#[tauri::command]
pub async fn glossary_delete_term(
    state: State<'_, AppState>,
    document_id: i64,
    term: TermRefDto,
) -> CommandResult<GlossaryChangeDto> {
    Ok(state
        .iris
        .delete_glossary_term(DocumentId(document_id), term.into())
        .await?
        .into())
}

#[tauri::command]
pub async fn glossary_list_global(
    state: State<'_, AppState>,
) -> CommandResult<DocumentGlossaryDto> {
    Ok((&state.iris.global_glossary().await?).into())
}

#[tauri::command]
pub async fn glossary_save_global_term(
    state: State<'_, AppState>,
    draft: TermDraftDto,
) -> CommandResult<GlossaryChangeDto> {
    Ok(state
        .iris
        .save_global_glossary_term(draft.into())
        .await?
        .into())
}

#[tauri::command]
pub async fn glossary_delete_global_term(
    state: State<'_, AppState>,
    source: String,
) -> CommandResult<GlossaryChangeDto> {
    Ok(state.iris.delete_global_glossary_term(source).await?.into())
}
