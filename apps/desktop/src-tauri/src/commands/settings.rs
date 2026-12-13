use iris_domain::language::LanguageCode;
use iris_engines::prompt::{generic_default_instructions, hymt_template};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::dto::SettingsDto;
use crate::dto_settings::{
    AdvancedSettingsDto, ConfigFileDto, GpuBackendDto, ProjectLinkDto, PromptInfoDto,
    SettingsInfoDto, SettingsLimitsDto,
};
use crate::error::{CommandResult, ErrorCode};
use crate::wiring::AppState;

const PROJECT_REPOSITORY_URL: &str = "https://github.com/shootmewolft/iris";
const PROJECT_ISSUES_URL: &str = "https://github.com/shootmewolft/iris/issues/new";

#[tauri::command]
pub async fn settings_get(state: State<'_, AppState>) -> CommandResult<SettingsDto> {
    Ok((&*state.config.lock().await).into())
}

#[tauri::command]
pub async fn settings_set(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: SettingsDto,
) -> CommandResult<SettingsDto> {
    let parse = |code: &str| LanguageCode::parse(code).map_err(|_| ErrorCode::InvalidLanguage);
    let target = parse(&settings.target_lang)?;
    let ui = settings.ui_language.as_deref().map(parse).transpose()?;
    let mut config = state.config.lock().await.clone();
    let target_changed = config.language.target != target;
    config.language.target = target.clone();
    config.language.ui = ui;
    config.appearance.theme = settings.theme.into();
    config.appearance.text_size = settings.text_size.into();
    state.save_config(&config).await?;
    state.iris.set_default_target(target);
    if target_changed {
        state.refresh_engine(&app).await?;
    }
    Ok((&config).into())
}

#[tauri::command]
pub async fn settings_advanced_get(
    state: State<'_, AppState>,
) -> CommandResult<AdvancedSettingsDto> {
    Ok((&*state.config.lock().await).into())
}

#[tauri::command]
pub async fn settings_advanced_set(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AdvancedSettingsDto,
) -> CommandResult<AdvancedSettingsDto> {
    let current = state.config.lock().await.clone();
    let next = settings.applied_to(&current)?;
    state.update_config(&app, next.clone()).await?;
    Ok((&next).into())
}

#[tauri::command]
pub async fn settings_info(state: State<'_, AppState>) -> CommandResult<SettingsInfoDto> {
    let configured_models = state.configured_models_dir().await;
    Ok(SettingsInfoDto {
        limits: SettingsLimitsDto::current(),
        prompt: PromptInfoDto {
            profile: state.active_prompt_style().await.map(Into::into),
            default_instructions: generic_default_instructions().to_owned(),
            fixed_template: hymt_template().to_owned(),
        },
        pending_database: state
            .pending_database_move()
            .map(|path| path.to_string_lossy().into_owned()),
        pending_models_dir: (configured_models != state.storage.models)
            .then(|| configured_models.to_string_lossy().into_owned()),
        gpu_backend: GpuBackendDto::bundled(),
        tesseract_available: state.tesseract_available(),
        cuda_available: state.cuda_available(),
    })
}

#[tauri::command]
pub async fn config_file(state: State<'_, AppState>) -> CommandResult<ConfigFileDto> {
    let path = state.config_path().to_path_buf();
    let text = tokio::fs::read_to_string(&path).await.unwrap_or_default();
    Ok(ConfigFileDto {
        path: path.to_string_lossy().into_owned(),
        text,
    })
}

#[tauri::command]
pub async fn config_file_open(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    let path = state.config_path().to_string_lossy().into_owned();
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|_| ErrorCode::Internal)?;
    Ok(())
}

#[tauri::command]
pub async fn project_link_open(app: AppHandle, link: ProjectLinkDto) -> CommandResult<()> {
    let url = match link {
        ProjectLinkDto::Repository => PROJECT_REPOSITORY_URL,
        ProjectLinkDto::Issues => PROJECT_ISSUES_URL,
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|_| ErrorCode::Internal)?;
    Ok(())
}
