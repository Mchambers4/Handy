use crate::managers::tts::{TtsModelInfo, TtsSettingsState};
use crate::managers::tts::TtsManager;
use crate::settings::{get_settings, write_settings, AppSettings, TtsProviderMode};
use keyring::Entry;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use specta::Type;
use tauri::{AppHandle, State};

const EXTERNAL_TTS_TOKEN_KEY_SERVICE: &str = "handy.external_tts";
const EXTERNAL_TTS_TOKEN_KEY_ACCOUNT: &str = "token_api_key";

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ExternalTtsProviderSettings {
    pub token_endpoint: Option<String>,
    pub tts_endpoint: Option<String>,
    pub token_api_key_masked: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TtsProviderSettingsState {
    pub mode: TtsProviderMode,
    pub external: ExternalTtsProviderSettings,
}

fn provider_keyring_entry() -> Result<Entry, String> {
    Entry::new(EXTERNAL_TTS_TOKEN_KEY_SERVICE, EXTERNAL_TTS_TOKEN_KEY_ACCOUNT)
        .map_err(|err| format!("Failed to open secure token storage: {err}"))
}

fn mask_secret(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return "".to_string();
    }

    let suffix = if trimmed.chars().count() <= 4 {
        trimmed.to_string()
    } else {
        trimmed
            .chars()
            .rev()
            .take(4)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>()
    };

    format!("••••{}", suffix)
}

fn read_masked_provider_secret() -> Result<Option<String>, String> {
    let entry = provider_keyring_entry()?;
    match entry.get_password() {
        Ok(secret) => {
            if secret.trim().is_empty() {
                Ok(None)
            } else {
                Ok(Some(mask_secret(&secret)))
            }
        }
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(format!("Failed to read secure token API key: {err}")),
    }
}

fn write_provider_secret(secret: &str) -> Result<(), String> {
    let entry = provider_keyring_entry()?;
    entry
        .set_password(secret)
        .map_err(|err| format!("Failed to save secure token API key: {err}"))
}

fn clear_provider_secret() -> Result<(), String> {
    let entry = provider_keyring_entry()?;
    match entry.delete_credential() {
        Ok(_) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(format!("Failed to clear secure token API key: {err}")),
    }
}

fn validate_optional_url(url: Option<&str>, field_name: &str) -> Result<(), String> {
    let Some(candidate) = url else {
        return Ok(());
    };

    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return Ok(());
    }

    Url::parse(trimmed).map_err(|err| format!("Invalid {}: {}", field_name, err))?;
    Ok(())
}

fn normalize_optional_string(value: Option<String>) -> Option<String> {
    value.and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

pub(crate) fn build_tts_provider_settings_state(
    settings: &AppSettings,
    token_api_key_masked: Option<String>,
) -> TtsProviderSettingsState {
    TtsProviderSettingsState {
        mode: settings.tts_provider_mode,
        external: ExternalTtsProviderSettings {
            token_endpoint: settings.tts_external_token_endpoint.clone(),
            tts_endpoint: settings.tts_external_endpoint.clone(),
            token_api_key_masked,
        },
    }
}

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

#[tauri::command]
#[specta::specta]
pub fn get_tts_provider_settings(app_handle: AppHandle) -> Result<TtsProviderSettingsState, String> {
    let settings = get_settings(&app_handle);
    let masked_key = read_masked_provider_secret()?;
    Ok(build_tts_provider_settings_state(&settings, masked_key))
}

#[tauri::command]
#[specta::specta]
pub fn update_tts_provider_settings(
    app_handle: AppHandle,
    tts_manager: State<'_, Arc<TtsManager>>,
    mode: Option<TtsProviderMode>,
    token_endpoint: Option<String>,
    tts_endpoint: Option<String>,
    token_api_key: Option<String>,
) -> Result<TtsProviderSettingsState, String> {
    validate_optional_url(token_endpoint.as_deref(), "token endpoint")?;
    validate_optional_url(tts_endpoint.as_deref(), "tts endpoint")?;

    let mut settings = get_settings(&app_handle);

    if let Some(next_mode) = mode {
        let mode_changed = settings.tts_provider_mode != next_mode;
        settings.tts_provider_mode = next_mode;
        if mode_changed {
            tts_manager.cancel_in_flight_playback_for_provider_switch();
        }
    }

    if token_endpoint.is_some() {
        settings.tts_external_token_endpoint = normalize_optional_string(token_endpoint);
    }

    if tts_endpoint.is_some() {
        settings.tts_external_endpoint = normalize_optional_string(tts_endpoint);
    }

    if let Some(secret) = token_api_key {
        let normalized = secret.trim().to_string();
        if normalized.is_empty() {
            clear_provider_secret()?;
        } else {
            write_provider_secret(&normalized)?;
        }
    }

    write_settings(&app_handle, settings.clone());
    let masked_key = read_masked_provider_secret()?;
    Ok(build_tts_provider_settings_state(&settings, masked_key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{get_default_settings, TtsProviderMode};

    #[test]
    fn mask_secret_hides_prefix_and_keeps_suffix() {
        let masked = mask_secret("abcd1234");
        assert_eq!(masked, "••••1234");
    }

    #[test]
    fn mask_secret_handles_short_values() {
        let masked = mask_secret("xyz");
        assert_eq!(masked, "••••xyz");
    }

    #[test]
    fn provider_settings_state_uses_masked_value() {
        let mut settings = get_default_settings();
        settings.tts_provider_mode = TtsProviderMode::External;
        settings.tts_external_token_endpoint = Some("https://example.com/token".to_string());
        settings.tts_external_endpoint = Some("https://example.com/tts".to_string());

        let state = build_tts_provider_settings_state(&settings, Some("••••4321".to_string()));

        assert!(matches!(state.mode, TtsProviderMode::External));
        assert_eq!(
            state.external.token_api_key_masked,
            Some("••••4321".to_string())
        );
    }

    #[test]
    fn validate_optional_url_accepts_valid_values() {
        let result = validate_optional_url(Some("https://example.com/path"), "token endpoint");
        assert!(result.is_ok());
    }

    #[test]
    fn validate_optional_url_rejects_invalid_values() {
        let result = validate_optional_url(Some("not a url"), "token endpoint");
        assert!(result.is_err());
    }
}
