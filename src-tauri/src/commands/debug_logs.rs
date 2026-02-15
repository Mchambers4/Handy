use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogSubscription, DebugLogTaxonomy, DebugLogsManager, DebugLogsSnapshot,
    TelemetryExportResult, TelemetryQuery, TelemetryQueryResult,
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

#[tauri::command]
#[specta::specta]
pub async fn telemetry_get_events(
    _app: AppHandle,
    debug_logs_manager: State<'_, Arc<DebugLogsManager>>,
    query: TelemetryQuery,
) -> Result<TelemetryQueryResult, String> {
    Ok(debug_logs_manager.query_events(query))
}

#[tauri::command]
#[specta::specta]
pub async fn telemetry_clear_events(
    _app: AppHandle,
    debug_logs_manager: State<'_, Arc<DebugLogsManager>>,
) -> Result<(), String> {
    debug_logs_manager.clear_events();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn telemetry_export_session(
    _app: AppHandle,
    debug_logs_manager: State<'_, Arc<DebugLogsManager>>,
    session_id: String,
) -> Result<TelemetryExportResult, String> {
    debug_logs_manager.export_session(&session_id)
}
