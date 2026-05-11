use crate::managers::llm_models::{LlmModelInfo, LlmModelManager};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
#[specta::specta]
pub async fn get_available_llm_models(
    model_manager: State<'_, Arc<LlmModelManager>>,
) -> Result<Vec<LlmModelInfo>, String> {
    Ok(model_manager.get_available_models())
}

#[tauri::command]
#[specta::specta]
pub async fn get_current_llm_model(app_handle: AppHandle) -> Result<String, String> {
    let settings = crate::settings::get_settings(&app_handle);
    Ok(settings.selected_llm_model_id.unwrap_or_default())
}

#[tauri::command]
#[specta::specta]
pub async fn set_active_llm_model(
    app_handle: AppHandle,
    model_manager: State<'_, Arc<LlmModelManager>>,
    model_id: String,
) -> Result<(), String> {
    let model_info = model_manager
        .get_model_info(&model_id)
        .ok_or_else(|| format!("LLM model not found: {}", model_id))?;

    if !model_info.is_downloaded {
        return Err(format!("LLM model not downloaded: {}", model_id));
    }

    model_manager
        .set_selected_model_id(&model_id)
        .map_err(|e| e.to_string())?;

    let _ = app_handle.emit("llm-model-selection-changed", model_id.clone());

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn download_llm_model(
    model_manager: State<'_, Arc<LlmModelManager>>,
    model_id: String,
) -> Result<(), String> {
    model_manager
        .download_model(&model_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn delete_llm_model(
    model_manager: State<'_, Arc<LlmModelManager>>,
    model_id: String,
) -> Result<(), String> {
    model_manager
        .delete_model(&model_id)
        .map_err(|e| e.to_string())
}
