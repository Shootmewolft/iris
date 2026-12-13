use tauri::State;

use crate::dto_notes::{SearchResultsDto, SearchScopeDto};
use crate::error::CommandResult;
use crate::wiring::AppState;

#[tauri::command]
pub async fn search_run(
    state: State<'_, AppState>,
    scope: SearchScopeDto,
    query: String,
) -> CommandResult<SearchResultsDto> {
    Ok((&state.iris.search(scope.into(), &query).await?).into())
}
