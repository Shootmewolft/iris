use std::path::PathBuf;

use iris_domain::library::DocumentId;
use tauri::State;

use crate::dto::ExportSummaryDto;
use crate::dto_export::ExportOptionsDto;
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn document_export(
    state: State<'_, AppState>,
    document_id: i64,
    options: ExportOptionsDto,
    path: PathBuf,
) -> CommandResult<ExportSummaryDto> {
    Ok(state
        .iris
        .export_document(
            DocumentId(document_id),
            options.into(),
            path,
            state.exporter.clone(),
        )
        .await?
        .into())
}

#[tauri::command]
pub async fn document_save_translated(
    state: State<'_, AppState>,
    document_id: i64,
    path: PathBuf,
) -> CommandResult<ExportSummaryDto> {
    Ok(state
        .iris
        .save_translated_copy(DocumentId(document_id), path, state.writer.clone())
        .await?
        .into())
}
