#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dto;
mod dto_export;
mod dto_library;
mod dto_models;
mod dto_notes;
mod dto_reader;
mod dto_settings;
mod dto_storage;
mod dto_study;
mod error;
mod events;
mod sources;
mod wiring;

use tauri::{Manager, RunEvent};
use tauri_specta::{Builder, collect_commands, collect_events};

const BINDINGS_PATH: &str = "../ui/src/shared/ipc/bindings.ts";

fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .dangerously_cast_bigints_to_number()
        .commands(collect_commands![
            commands::library::library_list,
            commands::library::document_open,
            commands::library::document_unlock,
            commands::library::document_delete,
            commands::library::document_retranslate,
            commands::library::library_health,
            commands::library::document_retry_damaged,
            commands::reader::section_get,
            commands::reader::section_render,
            commands::reader::section_regions,
            commands::reader::block_retranslate,
            commands::reader::block_translate_basic,
            commands::reader::block_edit,
            commands::reader::document_overview,
            commands::reader::block_retranslate_with_instruction,
            commands::reader::block_revert_edit,
            commands::reader::figure_render,
            commands::reader::chapter_translate,
            commands::export::document_export,
            commands::export::document_save_translated,
            commands::glossary::glossary_list,
            commands::glossary::glossary_page,
            commands::glossary::glossary_save_term,
            commands::glossary::glossary_delete_term,
            commands::glossary::glossary_list_global,
            commands::glossary::glossary_save_global_term,
            commands::glossary::glossary_delete_global_term,
            commands::engines::engine_status,
            commands::engines::engine_discover,
            commands::engines::engine_probe,
            commands::engines::developer_mode_set,
            commands::ocr::ocr_status,
            commands::ocr::ocr_install,
            commands::backup::backup_create,
            commands::backup::backup_restore,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::settings::settings_advanced_get,
            commands::settings::settings_advanced_set,
            commands::settings::settings_info,
            commands::settings::config_file,
            commands::settings::config_file_open,
            commands::settings::project_link_open,
            commands::storage_change::storage_move_database,
            commands::storage_change::storage_set_models_dir,
            commands::engines::engine_configure,
            commands::models::models_overview,
            commands::models::model_download,
            commands::models::model_cancel,
            commands::models::model_remove,
            commands::models::model_set_preferred,
            commands::models::onboarding_status,
            commands::models::onboarding_complete,
            commands::notes::notes_list,
            commands::notes::notes_section,
            commands::notes::note_add,
            commands::notes::note_update,
            commands::notes::note_delete,
            commands::search::search_run,
            commands::background::background_start,
            commands::background::background_pause,
            commands::background::background_progress,
            commands::background::background_list,
            commands::storage::storage_info,
            commands::sample::sample_open,
        ])
        .events(collect_events![
            events::TranslationQueued,
            events::TranslationStarted,
            events::TranslationDone,
            events::TranslationFailed,
            events::EngineFallback,
            events::EngineStatusChanged,
            events::SettingsChanged,
            events::ConfigFileChanged,
            events::ModelDownloadProgressed,
            events::ModelInstalled,
            events::ModelDownloadFailed,
            events::ModelDownloadCancelled,
            events::BackgroundTranslationProgressed,
            events::DocumentImportProgressed,
        ])
}

fn export_bindings(builder: &Builder<tauri::Wry>) -> anyhow::Result<()> {
    builder.export(specta_typescript::Typescript::default(), BINDINGS_PATH)?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let builder = specta_builder();
    #[cfg(debug_assertions)]
    export_bindings(&builder)?;
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app)?;
            let state = wiring::build(app.handle())?;
            app.manage(state);
            let watcher = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = watcher.state::<wiring::AppState>();
                state.watch_config(&watcher).await;
            });
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<wiring::AppState>();
                let _ = state.apply_engine(&handle).await;
                let _ = state.iris.resume_background_requests().await;
                state.resume_preferred_download(&handle).await;
                state.supervise_sidecar().await;
            });
            Ok(())
        })
        .build(tauri::generate_context!())?;
    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            tauri::async_runtime::block_on(handle.state::<wiring::AppState>().shutdown());
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn export_typescript_bindings() {
        assert!(super::export_bindings(&super::specta_builder()).is_ok());
    }
}
