use crate::managers::tts::{TtsModelInfo, TtsSettingsState};
use crate::managers::tts::TtsManager;
use crate::settings::{get_settings, write_settings, AppSettings};
use std::sync::Arc;
use tauri::{AppHandle, State};

pub(crate) fn map_tts_models_for_response(models: Vec<TtsModelInfo>) -> Vec<TtsModelInfo> {
    models
}

pub(crate) fn build_tts_settings_state(settings: &AppSettings) -> TtsSettingsState {
    TtsSettingsState {
        tts_enabled: settings.tts_enabled,
        selected_model_id: settings.selected_tts_model.clone(),
        model_unload_timeout_seconds: settings.tts_model_unload_timeout,
    }
}

pub(crate) fn set_selected_tts_model(settings: &mut AppSettings, model_id: String) {
    settings.selected_tts_model = Some(model_id);
}

pub(crate) fn apply_tts_settings_update(
    settings: &mut AppSettings,
    tts_enabled: Option<bool>,
    model_unload_timeout_seconds: Option<u64>,
) {
    if let Some(enabled) = tts_enabled {
        settings.tts_enabled = enabled;
    }

    settings.tts_model_unload_timeout = model_unload_timeout_seconds;
}

#[tauri::command]
#[specta::specta]
pub async fn list_tts_models(
    tts_manager: State<'_, Arc<TtsManager>>,
) -> Result<Vec<TtsModelInfo>, String> {
    Ok(map_tts_models_for_response(tts_manager.get_available_models()))
}

#[tauri::command]
#[specta::specta]
pub async fn get_tts_settings(
    tts_manager: State<'_, Arc<TtsManager>>,
) -> Result<TtsSettingsState, String> {
    Ok(tts_manager.get_settings_state())
}

#[tauri::command]
#[specta::specta]
pub async fn download_tts_model(
    tts_manager: State<'_, Arc<TtsManager>>,
    model_id: String,
) -> Result<(), String> {
    tts_manager
        .download_model(&model_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn select_tts_model(app_handle: AppHandle, model_id: String) -> Result<(), String> {
    let mut settings = get_settings(&app_handle);
    set_selected_tts_model(&mut settings, model_id);
    write_settings(&app_handle, settings);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn update_tts_settings(
    app_handle: AppHandle,
    tts_enabled: Option<bool>,
    model_unload_timeout_seconds: Option<u64>,
) -> Result<TtsSettingsState, String> {
    let mut settings = get_settings(&app_handle);
    apply_tts_settings_update(&mut settings, tts_enabled, model_unload_timeout_seconds);
    write_settings(&app_handle, settings.clone());

    Ok(build_tts_settings_state(&settings))
}
