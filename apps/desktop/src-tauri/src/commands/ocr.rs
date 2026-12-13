use iris_models::ocr_pack::OcrPack;
use serde::Serialize;
use specta::Type;
use tauri::State;
use tokio_util::sync::CancellationToken;

use crate::error::{CommandResult, ErrorCode};
use crate::wiring::AppState;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OcrStatusDto {
    pub installed: bool,
    pub size_bytes: f64,
}

fn status(pack: &OcrPack, state: &AppState) -> OcrStatusDto {
    OcrStatusDto {
        installed: pack.is_installed(&state.ocr_models_dir),
        size_bytes: pack.total_bytes() as f64,
    }
}

#[tauri::command]
pub async fn ocr_status(state: State<'_, AppState>) -> CommandResult<OcrStatusDto> {
    let pack = OcrPack::official().map_err(|_| ErrorCode::ModelStorage)?;
    Ok(status(&pack, &state))
}

#[tauri::command]
pub async fn ocr_install(state: State<'_, AppState>) -> CommandResult<OcrStatusDto> {
    let pack = OcrPack::official().map_err(|_| ErrorCode::ModelStorage)?;
    pack.install(&state.ocr_models_dir, &CancellationToken::new(), |_| {})
        .await
        .map_err(|_| ErrorCode::ModelStorage)?;
    Ok(status(&pack, &state))
}
