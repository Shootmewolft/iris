use tauri::State;

use crate::dto_storage::StorageInfoDto;
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn storage_info(state: State<'_, AppState>) -> CommandResult<StorageInfoDto> {
    let hardware = state.models.hardware().await;
    Ok(StorageInfoDto::new(
        &state.storage.database,
        &state.storage.models,
        state.storage.home.as_deref(),
        hardware.free_disk_bytes,
    ))
}
