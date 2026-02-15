use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogSubscription, DebugLogTaxonomy, DebugLogsManager, DebugLogsSnapshot,
};
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
#[specta::specta]
pub async fn get_debug_logs_snapshot(
    _app: AppHandle,
    debug_logs_manager: State<'_, Arc<DebugLogsManager>>,
    severities: Option<Vec<DebugLogSeverity>>,
    tags: Option<Vec<String>>,
) -> Result<DebugLogsSnapshot, String> {
    Ok(debug_logs_manager.get_snapshot(severities, tags))
}

#[tauri::command]
#[specta::specta]
pub async fn get_debug_log_taxonomy(
    _app: AppHandle,
    debug_logs_manager: State<'_, Arc<DebugLogsManager>>,
) -> Result<DebugLogTaxonomy, String> {
    Ok(debug_logs_manager.get_taxonomy())
}

#[tauri::command]
#[specta::specta]
pub async fn subscribe_debug_logs(
    _app: AppHandle,
    debug_logs_manager: State<'_, Arc<DebugLogsManager>>,
) -> Result<DebugLogSubscription, String> {
    Ok(debug_logs_manager.subscribe())
}
