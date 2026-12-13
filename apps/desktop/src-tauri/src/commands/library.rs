use std::path::PathBuf;

use iris_domain::library::{DocumentId, DocumentPassword};
use tauri::State;

use crate::dto::DocumentDto;
use crate::dto_library::DocumentHealthDto;
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn library_list(state: State<'_, AppState>) -> CommandResult<Vec<DocumentDto>> {
    Ok(state.iris.library()?.iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn document_open(
    state: State<'_, AppState>,
    path: String,
    password: Option<String>,
) -> CommandResult<DocumentDto> {
    let password = password.map(DocumentPassword::new);
    Ok((&state
        .iris
        .open_document(PathBuf::from(path), password)
        .await?)
        .into())
}

#[tauri::command]
pub async fn document_unlock(
    state: State<'_, AppState>,
    document_id: i64,
    password: String,
) -> CommandResult<()> {
    state
        .iris
        .unlock_document(DocumentId(document_id), DocumentPassword::new(password))
        .await?;
    Ok(())
}

#[tauri::command]
pub async fn document_delete(state: State<'_, AppState>, document_id: i64) -> CommandResult<()> {
    state.iris.delete_document(DocumentId(document_id))?;
    Ok(())
}

#[tauri::command]
pub async fn document_retranslate(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<()> {
    state.iris.retranslate_document(DocumentId(document_id))?;
    Ok(())
}

#[tauri::command]
pub async fn library_health(state: State<'_, AppState>) -> CommandResult<Vec<DocumentHealthDto>> {
    Ok(state
        .iris
        .library_health()?
        .iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn document_retry_damaged(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<DocumentHealthDto> {
    Ok((&state.iris.retry_damaged(DocumentId(document_id)).await?).into())
}
