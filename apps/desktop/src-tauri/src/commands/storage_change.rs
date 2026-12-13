use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::error::{CommandResult, ErrorCode};
use crate::wiring::AppState;

#[tauri::command]
pub async fn storage_move_database(
    state: State<'_, AppState>,
    folder: String,
) -> CommandResult<()> {
    state.stage_database_move(&PathBuf::from(folder)).await
}

#[tauri::command]
pub async fn storage_set_models_dir(
    app: AppHandle,
    state: State<'_, AppState>,
    folder: String,
) -> CommandResult<()> {
    let folder = PathBuf::from(folder);
    if !folder.is_dir() {
        return Err(ErrorCode::FileNotFound.into());
    }
    let mut config = state.config.lock().await.clone();
    config.storage.models_dir = Some(folder);
    state.update_config(&app, config).await
}
