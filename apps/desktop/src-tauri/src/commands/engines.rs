use iris_config::{EngineConfig, EngineOrigin, resolve_user_path};
use iris_domain::language::LanguageCode;
use iris_engines::discovery::{
    DISCOVERY_TIMEOUT, LocalProvider, ProbeTarget, discover_engines, discover_local_engines,
};
use tauri::{AppHandle, Manager, State};

use crate::dto::{DiscoveredServerDto, EngineChoiceDto, EngineOriginDto, EngineStatusDto};
use crate::error::{CommandResult, ErrorCode};
use crate::wiring::{AppState, model_name};

const CPU_ONLY_LAYERS: u32 = 0;

#[tauri::command]
pub async fn engine_status(state: State<'_, AppState>) -> CommandResult<EngineStatusDto> {
    Ok(state.status().await)
}

#[tauri::command]
pub async fn developer_mode_set(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> CommandResult<EngineStatusDto> {
    let mut config = state.config.lock().await.clone();
    config.advanced.developer_mode = enabled;
    state.save_config(&config).await?;
    Ok(state.announce(&app).await)
}

#[tauri::command]
pub async fn engine_discover() -> CommandResult<Vec<DiscoveredServerDto>> {
    Ok(discover_local_engines()
        .await
        .iter()
        .map(Into::into)
        .collect())
}

#[tauri::command]
pub async fn engine_probe(base_url: String) -> CommandResult<Option<DiscoveredServerDto>> {
    let target = ProbeTarget {
        provider: LocalProvider::LmStudio,
        base_url,
    };
    Ok(discover_engines(&[target], DISCOVERY_TIMEOUT)
        .await
        .first()
        .map(|server| DiscoveredServerDto {
            origin: EngineOriginDto::Custom,
            ..server.into()
        }))
}

#[tauri::command]
pub async fn engine_configure(
    app: AppHandle,
    state: State<'_, AppState>,
    choice: EngineChoiceDto,
) -> CommandResult<EngineStatusDto> {
    let target =
        LanguageCode::parse(&choice.target_lang).map_err(|_| ErrorCode::InvalidLanguage)?;
    let origin = EngineOrigin::from(choice.origin);
    let home = app.path().home_dir().map_err(|_| ErrorCode::Internal)?;
    let gguf_path = choice
        .gguf_path
        .as_deref()
        .map(|raw| resolve_user_path(raw, &home));
    if gguf_path.as_deref().is_some_and(|path| !path.is_file()) {
        return Err(ErrorCode::FileNotFound.into());
    }
    let model = match origin {
        EngineOrigin::Sidecar => gguf_path.as_deref().and_then(model_name),
        _ => choice.model,
    }
    .ok_or(ErrorCode::EngineMissingModel)?;
    let mut config = state.config.lock().await.clone();
    config.language.target = target.clone();
    state.iris.set_default_target(target);
    config.engine = Some(EngineConfig {
        origin,
        base_url: choice.base_url,
        model,
        gguf_path,
        prompt_style: choice.prompt_style.into(),
        gpu_layers: CPU_ONLY_LAYERS,
        context_size: EngineConfig::DEFAULT_CONTEXT_SIZE,
    });
    config.models.preferred = None;
    state.save_config(&config).await?;
    state.apply_engine(&app).await
}
