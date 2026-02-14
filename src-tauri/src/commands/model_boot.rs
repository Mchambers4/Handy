use crate::managers::model_boot::ModelBootManager;
use crate::managers::model_boot_types::{BootStatus, ProvisioningState, StartProvisioningResponse};
use std::sync::Arc;
use tauri::State;

#[tauri::command]
#[specta::specta]
pub async fn model_boot_status(
    model_boot_manager: State<'_, Arc<ModelBootManager>>,
) -> Result<BootStatus, String> {
    model_boot_manager
        .model_boot_status()
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn start_model_provisioning(
    model_boot_manager: State<'_, Arc<ModelBootManager>>,
) -> Result<StartProvisioningResponse, String> {
    model_boot_manager
        .start_model_provisioning()
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_model_provisioning_state(
    model_boot_manager: State<'_, Arc<ModelBootManager>>,
) -> Result<ProvisioningState, String> {
    model_boot_manager
        .get_model_provisioning_state()
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn retry_failed_model_provisioning(
    model_boot_manager: State<'_, Arc<ModelBootManager>>,
) -> Result<StartProvisioningResponse, String> {
    model_boot_manager
        .retry_failed_model_provisioning()
        .map_err(|e| e.to_string())
}
