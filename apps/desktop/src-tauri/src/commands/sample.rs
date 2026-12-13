use tauri::State;

use crate::dto::DocumentDto;
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn sample_open(state: State<'_, AppState>) -> CommandResult<DocumentDto> {
    Ok((&state
        .iris
        .open_document(state.storage.sample_book.clone(), None)
        .await?)
        .into())
}
