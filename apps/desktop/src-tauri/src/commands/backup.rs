use std::path::PathBuf;

use tauri::State;

use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn backup_create(state: State<'_, AppState>, path: String) -> CommandResult<()> {
    state.create_backup(PathBuf::from(path)).await
}

#[tauri::command]
pub async fn backup_restore(state: State<'_, AppState>, path: String) -> CommandResult<()> {
    state.stage_restore(PathBuf::from(path)).await
}
