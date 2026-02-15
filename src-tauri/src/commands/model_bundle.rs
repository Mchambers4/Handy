use crate::managers::model_bundle::{
    InstallModelBundleRequest, InstallModelBundleResponse, ModelBundleManager,
};
use std::sync::Arc;
use tauri::State;

#[tauri::command]
#[specta::specta]
pub async fn install_model_bundle(
    manager: State<'_, Arc<ModelBundleManager>>,
    request: InstallModelBundleRequest,
) -> Result<InstallModelBundleResponse, String> {
    match manager.install_model_bundle(request).await {
        Ok(response) => Ok(response),
        Err(error) => Err(error.to_string()),
    }
}
