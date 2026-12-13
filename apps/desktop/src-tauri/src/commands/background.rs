use iris_domain::library::DocumentId;
use tauri::State;

use crate::dto_notes::BackgroundProgressDto;
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn background_start(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<BackgroundProgressDto> {
    Ok(state
        .iris
        .translate_document(DocumentId(document_id))
        .await?
        .into())
}

#[tauri::command]
pub async fn background_pause(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<BackgroundProgressDto> {
    Ok(state
        .iris
        .pause_background(DocumentId(document_id))
        .await?
        .into())
}

#[tauri::command]
pub async fn background_progress(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<Option<BackgroundProgressDto>> {
    Ok(state
        .iris
        .background_progress(DocumentId(document_id))
        .await?
        .map(Into::into))
}

#[tauri::command]
pub async fn background_list(
    state: State<'_, AppState>,
) -> CommandResult<Vec<BackgroundProgressDto>> {
    Ok(state
        .iris
        .background_overview()
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}
