use iris_domain::models::ModelId;
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State};

use crate::dto::EngineStatusDto;
use crate::dto_models::{ModelsOverviewDto, OverviewContext};
use crate::error::{CommandResult, ErrorCode};
use crate::wiring::AppState;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingStatusDto {
    pub done: bool,
    pub preferred_model: Option<String>,
}

fn model_id(raw: &str) -> CommandResult<ModelId> {
    ModelId::new(raw).map_err(|_| ErrorCode::UnknownModel.into())
}

#[tauri::command]
pub async fn models_overview(state: State<'_, AppState>) -> CommandResult<ModelsOverviewDto> {
    let overview = state.models.overview().await;
    let preferred = state.preferred_model().await;
    let active = state.active_model().await;
    let pair = state.reading_pair().await;
    Ok(ModelsOverviewDto::new(
        &overview,
        &OverviewContext {
            preferred: preferred.as_ref(),
            active: active.as_ref(),
            pair: &pair,
        },
    ))
}

#[tauri::command]
pub async fn model_download(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> CommandResult<()> {
    state.start_download(&app, &self::model_id(&model_id)?)
}

#[tauri::command]
pub async fn model_cancel(state: State<'_, AppState>, model_id: String) -> CommandResult<bool> {
    Ok(state.models.cancel(&self::model_id(&model_id)?))
}

#[tauri::command]
pub async fn model_remove(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> CommandResult<()> {
    state.remove_model(&app, &self::model_id(&model_id)?).await
}

#[tauri::command]
pub async fn model_set_preferred(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: Option<String>,
) -> CommandResult<EngineStatusDto> {
    let id = model_id.as_deref().map(self::model_id).transpose()?;
    state.set_preferred_model(&app, id).await
}

#[tauri::command]
pub async fn onboarding_status(state: State<'_, AppState>) -> CommandResult<OnboardingStatusDto> {
    let done = state.config.lock().await.onboarding_done;
    Ok(OnboardingStatusDto {
        done,
        preferred_model: state
            .preferred_model()
            .await
            .map(|id| id.as_str().to_owned()),
    })
}

#[tauri::command]
pub async fn onboarding_complete(state: State<'_, AppState>) -> CommandResult<()> {
    state.complete_onboarding().await
}
