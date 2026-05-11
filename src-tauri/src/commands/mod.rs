pub mod audio;
pub mod debug_logs;
pub mod history;
pub mod llm_models;
pub mod local_llm;
pub mod model_boot;
pub mod model_bundle;
pub mod models;
pub mod qa;
pub mod report_versions;
pub mod transcription;
pub mod tts;

#[cfg(test)]
mod tts_tests;

use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEventInput, TelemetryOutcome, TelemetryStage,
};
use crate::settings::{get_settings, write_settings, AppSettings, LogLevel};
use crate::utils::cancel_current_operation;
use serde::Serialize;
use serde_json::Value;
use specta::Type;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

fn emit_command_telemetry(
    app: &AppHandle,
    action: &str,
    outcome: TelemetryOutcome,
    message: &str,
    level: DebugLogSeverity,
) {
    if let Some(debug_logs_manager) = app.try_state::<Arc<DebugLogsManager>>() {
        let mut safe_context = HashMap::new();
        safe_context.insert("action".to_string(), action.to_string());

        let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
            level,
            event: "command.lifecycle".to_string(),
            stage: TelemetryStage::Ui,
            outcome,
            tag: "architectural.command".to_string(),
            message: message.to_string(),
            source: Some("commands.mod".to_string()),
            context: None,
            session_id: None,
            entity_ids: None,
            duration_ms: None,
            error: None,
            safe_context: Some(safe_context),
        });
    }
}

#[tauri::command]
#[specta::specta]
pub fn cancel_operation(app: AppHandle) {
    cancel_current_operation(&app);
}

#[tauri::command]
#[specta::specta]
pub fn get_app_dir_path(app: AppHandle) -> Result<String, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    emit_command_telemetry(
        &app,
        "get_app_dir_path",
        TelemetryOutcome::Success,
        "Resolved app data directory",
        DebugLogSeverity::Debug,
    );

    Ok(app_data_dir.to_string_lossy().to_string())
}

#[tauri::command]
#[specta::specta]
pub fn get_app_settings(app: AppHandle) -> Result<AppSettings, String> {
    Ok(get_settings(&app))
}

#[tauri::command]
#[specta::specta]
pub fn get_default_settings() -> Result<AppSettings, String> {
    Ok(crate::settings::get_default_settings())
}

#[tauri::command]
#[specta::specta]
pub fn get_log_dir_path(app: AppHandle) -> Result<String, String> {
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| format!("Failed to get log directory: {}", e))?;

    emit_command_telemetry(
        &app,
        "get_log_dir_path",
        TelemetryOutcome::Success,
        "Resolved log directory",
        DebugLogSeverity::Debug,
    );

    Ok(log_dir.to_string_lossy().to_string())
}

#[specta::specta]
#[tauri::command]
pub fn set_log_level(app: AppHandle, level: LogLevel) -> Result<(), String> {
    let tauri_log_level: tauri_plugin_log::LogLevel = level.into();
    let log_level: log::Level = tauri_log_level.into();
    // Update the file log level atomic so the filter picks up the new level
    crate::FILE_LOG_LEVEL.store(
        log_level.to_level_filter() as u8,
        std::sync::atomic::Ordering::Relaxed,
    );

    let mut settings = get_settings(&app);
    settings.log_level = level;
    write_settings(&app, settings);

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_recordings_folder(app: AppHandle) -> Result<(), String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    let recordings_dir = app_data_dir.join("recordings");

    let path = recordings_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open recordings folder: {}", e))?;

    emit_command_telemetry(
        &app,
        "open_recordings_folder",
        TelemetryOutcome::Success,
        "Opened recordings folder",
        DebugLogSeverity::Info,
    );

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), String> {
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| format!("Failed to get log directory: {}", e))?;

    let path = log_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open log directory: {}", e))?;

    emit_command_telemetry(
        &app,
        "open_log_dir",
        TelemetryOutcome::Success,
        "Opened log directory",
        DebugLogSeverity::Info,
    );

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_app_data_dir(app: AppHandle) -> Result<(), String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    let path = app_data_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open app data directory: {}", e))?;

    emit_command_telemetry(
        &app,
        "open_app_data_dir",
        TelemetryOutcome::Success,
        "Opened app data directory",
        DebugLogSeverity::Info,
    );

    Ok(())
}

#[derive(Serialize, Type)]
pub struct ServerDefaultSettingsPayload {
    pub default_json_url: String,
    pub settings_json: String,
}

fn find_default_json_url(value: &Value) -> Option<String> {
    match value {
        Value::String(raw) => {
            let lower = raw.to_lowercase();
            if lower.contains("default") && lower.contains(".json") {
                Some(raw.clone())
            } else {
                None
            }
        }
        Value::Array(items) => items.iter().find_map(find_default_json_url),
        Value::Object(map) => {
            let direct_keys = [
                "defaultJsonUrl",
                "default_json_url",
                "default_url",
                "default",
                "url",
                "sas_url",
                "sasUrl",
            ];

            for key in direct_keys {
                if let Some(Value::String(candidate)) = map.get(key) {
                    let lower = candidate.to_lowercase();
                    if key != "url" || (lower.contains("default") && lower.contains(".json")) {
                        return Some(candidate.clone());
                    }
                }
            }

            if let Some(Value::String(candidate)) = map.get("default.json") {
                return Some(candidate.clone());
            }

            map.values().find_map(find_default_json_url)
        }
        _ => None,
    }
}

#[tauri::command]
#[specta::specta]
pub async fn fetch_server_default_settings(
    app: AppHandle,
    metadata_url: String,
) -> Result<ServerDefaultSettingsPayload, String> {
    let client = reqwest::Client::new();

    let mut resolved_metadata_url = reqwest::Url::parse(&metadata_url)
        .map_err(|e| format!("invalid metadata URL '{}': {}", metadata_url, e))?;

    let retained_pairs: Vec<(String, String)> = resolved_metadata_url
        .query_pairs()
        .filter(|(key, _)| key != "version")
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();

    {
        let mut query = resolved_metadata_url.query_pairs_mut();
        query.clear();
        for (key, value) in retained_pairs {
            query.append_pair(&key, &value);
        }
        query.append_pair("version", "v1");
    }

    let api_key = std::env::var("BP_API_KEY")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            std::env::var("BP_PROMPTS_API_KEY")
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
        .or_else(|| {
            get_settings(&app)
                .tts_external_token_api_key
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
        .ok_or_else(|| {
            "Missing API key for prompts sync (set BP_API_KEY/BP_PROMPTS_API_KEY)".to_string()
        })?;

    let metadata_response = client
        .post(resolved_metadata_url.clone())
        .header("x-api-key", &api_key)
        .header("authorization", format!("Bearer {api_key}"))
        .json(&serde_json::json!({
            "version": "v1",
            "packageFilename": "defaults.json"
        }))
        .send()
        .await
        .map_err(|e| format!("metadata request failed: {}", e))?;

    if !metadata_response.status().is_success() {
        return Err(format!(
            "metadata request returned {} ({})",
            metadata_response.status(),
            resolved_metadata_url
        ));
    }

    let metadata_payload: Value = metadata_response
        .json()
        .await
        .map_err(|e| format!("metadata JSON parse failed: {}", e))?;

    let default_json_url = metadata_payload
        .get("package")
        .and_then(|package| package.get("url"))
        .and_then(Value::as_str)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| find_default_json_url(&metadata_payload))
        .ok_or_else(|| "package.url not found in metadata payload".to_string())?;

    let settings_response = client
        .get(&default_json_url)
        .send()
        .await
        .map_err(|e| format!("default.json request failed: {}", e))?;

    if !settings_response.status().is_success() {
        return Err(format!(
            "default.json request returned {}",
            settings_response.status()
        ));
    }

    let settings_json = settings_response
        .text()
        .await
        .map_err(|e| format!("default.json read failed: {}", e))?;

    Ok(ServerDefaultSettingsPayload {
        default_json_url,
        settings_json,
    })
}

/// Check if Apple Intelligence is available on this device.
/// Called by the frontend when the user selects Apple Intelligence provider.
#[specta::specta]
#[tauri::command]
pub fn check_apple_intelligence_available() -> bool {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        crate::apple_intelligence::check_apple_intelligence_availability()
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        false
    }
}

/// Try to initialize Enigo (keyboard/mouse simulation).
/// On macOS, this will return an error if accessibility permissions are not granted.
#[specta::specta]
#[tauri::command]
pub fn initialize_enigo(app: AppHandle) -> Result<(), String> {
    use crate::input::EnigoState;

    // Check if already initialized
    if app.try_state::<EnigoState>().is_some() {
        log::debug!("Enigo already initialized");
        emit_command_telemetry(
            &app,
            "initialize_enigo",
            TelemetryOutcome::Success,
            "Enigo already initialized",
            DebugLogSeverity::Debug,
        );
        return Ok(());
    }

    // Try to initialize
    match EnigoState::new() {
        Ok(enigo_state) => {
            app.manage(enigo_state);
            log::info!("Enigo initialized successfully after permission grant");
            if let Some(debug_logs_manager) = app.try_state::<Arc<DebugLogsManager>>() {
                let _ = debug_logs_manager.push_event(
                    "Enigo initialized successfully after permission grant".to_string(),
                    DebugLogSeverity::Info,
                    "operational.shortcut".to_string(),
                    Some("commands.initialize_enigo".to_string()),
                    None,
                );
            }
            emit_command_telemetry(
                &app,
                "initialize_enigo",
                TelemetryOutcome::Success,
                "Enigo initialized",
                DebugLogSeverity::Info,
            );
            Ok(())
        }
        Err(e) => {
            if cfg!(target_os = "macos") {
                log::warn!(
                    "Failed to initialize Enigo: {} (accessibility permissions may not be granted)",
                    e
                );
            } else {
                log::warn!("Failed to initialize Enigo: {}", e);
            }
            emit_command_telemetry(
                &app,
                "initialize_enigo",
                TelemetryOutcome::Error,
                "Enigo initialization failed",
                DebugLogSeverity::Warn,
            );
            Err(format!("Failed to initialize input system: {}", e))
        }
    }
}

/// Marker state to track if shortcuts have been initialized.
pub struct ShortcutsInitialized;

/// Initialize keyboard shortcuts.
/// On macOS, this should be called after accessibility permissions are granted.
/// This is idempotent - calling it multiple times is safe.
#[specta::specta]
#[tauri::command]
pub fn initialize_shortcuts(app: AppHandle) -> Result<(), String> {
    // Check if already initialized
    if app.try_state::<ShortcutsInitialized>().is_some() {
        log::debug!("Shortcuts already initialized");
        emit_command_telemetry(
            &app,
            "initialize_shortcuts",
            TelemetryOutcome::Success,
            "Shortcuts already initialized",
            DebugLogSeverity::Debug,
        );
        return Ok(());
    }

    // Initialize shortcuts
    crate::shortcut::init_shortcuts(&app);

    // Mark as initialized
    app.manage(ShortcutsInitialized);

    log::info!("Shortcuts initialized successfully");
    if let Some(debug_logs_manager) = app.try_state::<Arc<DebugLogsManager>>() {
        let _ = debug_logs_manager.push_event(
            "Shortcuts initialized successfully".to_string(),
            DebugLogSeverity::Info,
            "operational.shortcut".to_string(),
            Some("commands.initialize_shortcuts".to_string()),
            None,
        );
    }
    emit_command_telemetry(
        &app,
        "initialize_shortcuts",
        TelemetryOutcome::Success,
        "Shortcuts initialized",
        DebugLogSeverity::Info,
    );
    Ok(())
}
