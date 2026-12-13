use iris_domain::library::DocumentId;
use iris_domain::notes::NoteId;
use tauri::State;

use crate::dto_notes::{HighlightColorDto, NoteDraftDto, NoteDto};
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn notes_list(
    state: State<'_, AppState>,
    document_id: i64,
) -> CommandResult<Vec<NoteDto>> {
    Ok(state
        .iris
        .document_notes(DocumentId(document_id))
        .await?
        .iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn notes_section(
    state: State<'_, AppState>,
    document_id: i64,
    section: u32,
) -> CommandResult<Vec<NoteDto>> {
    Ok(state
        .iris
        .section_notes(DocumentId(document_id), section)
        .await?
        .iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn note_add(
    state: State<'_, AppState>,
    document_id: i64,
    draft: NoteDraftDto,
) -> CommandResult<NoteDto> {
    Ok((&state
        .iris
        .add_note(DocumentId(document_id), draft.into())
        .await?)
        .into())
}

#[tauri::command]
pub async fn note_update(
    state: State<'_, AppState>,
    document_id: i64,
    note_id: i64,
    text: String,
    color: Option<HighlightColorDto>,
) -> CommandResult<NoteDto> {
    Ok((&state
        .iris
        .update_note(
            DocumentId(document_id),
            NoteId(note_id),
            text,
            color.map(Into::into),
        )
        .await?)
        .into())
}

#[tauri::command]
pub async fn note_delete(
    state: State<'_, AppState>,
    document_id: i64,
    note_id: i64,
) -> CommandResult<()> {
    Ok(state
        .iris
        .delete_note(DocumentId(document_id), NoteId(note_id))
        .await?)
}
