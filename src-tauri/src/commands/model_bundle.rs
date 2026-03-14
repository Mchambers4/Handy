use crate::managers::model_bundle::{
    InstallModelBundleRequest, InstallModelBundleResponse, ModelBundleManager,
};
use crate::settings;
use std::sync::Arc;
use tauri::AppHandle;
use tauri::Manager;
use tauri::State;

#[tauri::command]
#[specta::specta]
pub async fn install_model_bundle(
    app: AppHandle,
    manager: State<'_, Arc<ModelBundleManager>>,
    mut request: InstallModelBundleRequest,
) -> Result<InstallModelBundleResponse, String> {
    if request.api_key.trim().is_empty() {
        let persisted_settings = settings::get_settings(&app);
        let fallback_api_key = persisted_settings
            .tts_external_token_api_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "Missing Blue Partner Key".to_string())?;
        request.api_key = fallback_api_key.to_string();
    }

    match manager.install_model_bundle(request).await {
        Ok(response) => Ok(response),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
#[specta::specta]
pub fn is_model_bundle_installed(app: AppHandle) -> Result<bool, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    Ok(ModelBundleManager::is_model_bundle_installed(&app_data_dir))
}
