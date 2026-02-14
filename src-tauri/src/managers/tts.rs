use crate::settings::{get_settings, TtsProviderMode};
use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait};
use futures_util::StreamExt;
use log::{debug, warn};
use rodio::OutputStreamBuilder;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Write};
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager};

const TRUSTED_TTS_DOWNLOAD_HOSTS: [&str; 2] = ["blob.handy.computer", "huggingface.co"];
const EXTERNAL_TTS_TOKEN_KEY_SERVICE: &str = "handy.external_tts";
const EXTERNAL_TTS_TOKEN_KEY_ACCOUNT: &str = "token_api_key";
const EXTERNAL_TOKEN_REFRESH_SAFETY_WINDOW_MS: i64 = 30_000;
const EXTERNAL_TOKEN_DEFAULT_LIFETIME_MS: i64 = 10 * 60 * 1000;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TtsModelInfo {
    pub id: String,
    pub display_name: String,
    pub language: String,
    pub installed: bool,
    pub downloading: bool,
    pub partial_size: u64,
    pub download_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TtsDownloadProgress {
    pub model_id: String,
    pub downloaded: u64,
    pub total: u64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TtsSettingsState {
    pub tts_enabled: bool,
    pub selected_model_id: Option<String>,
    pub model_unload_timeout_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub enum TtsPlaybackRequestStatus {
    Queued,
    Tokenizing,
    Synthesizing,
    Playing,
    Finished,
    Failed,
    Canceled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct TtsPlaybackRequest {
    pub request_id: String,
    pub text: String,
    pub status: TtsPlaybackRequestStatus,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ExternalTokenCacheEntry {
    pub access_token: String,
    pub expires_at_epoch_ms: i64,
}

#[derive(Debug, Clone)]
pub(crate) enum ExternalSynthesisResponse {
    StreamWav(Vec<u8>),
    FileUrl(String),
}

pub struct TtsManager {
    app_handle: AppHandle,
    models_dir: PathBuf,
    available_models: Mutex<HashMap<String, TtsModelInfo>>,
    speaking_lock: Mutex<()>,
    active_playback_request_id: Mutex<Option<String>>,
    external_token_cache: Mutex<Option<ExternalTokenCacheEntry>>,
    playback_request_counter: AtomicU64,
}

impl TtsManager {
    fn now_epoch_ms() -> i64 {
        chrono::Utc::now().timestamp_millis()
    }

    pub(crate) fn is_token_reusable(entry: &ExternalTokenCacheEntry, now_epoch_ms: i64) -> bool {
        now_epoch_ms + EXTERNAL_TOKEN_REFRESH_SAFETY_WINDOW_MS < entry.expires_at_epoch_ms
    }

    pub(crate) fn is_request_canceled(active_request_id: Option<&str>, request_id: &str) -> bool {
        active_request_id != Some(request_id)
    }

    fn read_external_token_api_key(&self) -> Result<String> {
        let entry = keyring::Entry::new(EXTERNAL_TTS_TOKEN_KEY_SERVICE, EXTERNAL_TTS_TOKEN_KEY_ACCOUNT)
            .map_err(|err| anyhow::anyhow!("token: cannot access secure token storage ({})", err))?;

        let key = entry
            .get_password()
            .map_err(|err| anyhow::anyhow!("token: external token API key is missing ({})", err))?;

        let trimmed = key.trim();
        if trimmed.is_empty() {
            return Err(anyhow::anyhow!("token: external token API key is missing"));
        }

        Ok(trimmed.to_string())
    }

    fn begin_playback_request(&self, request_id: &str) {
        let mut active = self.active_playback_request_id.lock().unwrap();
        *active = Some(request_id.to_string());
    }

    fn complete_playback_request(&self, request_id: &str) {
        let mut active = self.active_playback_request_id.lock().unwrap();
        if active.as_deref() == Some(request_id) {
            *active = None;
        }
    }

    fn is_playback_request_active(&self, request_id: &str) -> bool {
        let active = self.active_playback_request_id.lock().unwrap().clone();
        !Self::is_request_canceled(active.as_deref(), request_id)
    }

    fn finish_as_canceled(&self, request_id: &str) {
        self.complete_playback_request(request_id);
        let _ = self
            .app_handle
            .emit("tts-playback-canceled", serde_json::json!({ "requestId": request_id }));
    }

    pub fn cancel_in_flight_playback_for_provider_switch(&self) {
        let canceled = {
            let mut active = self.active_playback_request_id.lock().unwrap();
            active.take()
        };

        if let Some(request_id) = canceled {
            let _ = self
                .app_handle
                .emit("tts-playback-canceled", serde_json::json!({ "requestId": request_id }));
        }
    }

    async fn fetch_external_access_token(
        &self,
        client: &reqwest::Client,
        token_endpoint: &str,
        token_api_key: &str,
    ) -> Result<ExternalTokenCacheEntry> {
        let response = client
            .post(token_endpoint)
            .header("x-api-key", token_api_key)
            .send()
            .await
            .map_err(|err| anyhow::anyhow!("token: request failed ({})", err))?;

        let status = response.status();
        if !status.is_success() {
            return Err(anyhow::anyhow!(
                "token: upstream returned HTTP {}",
                status
            ));
        }

        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_string();

        let body = response
            .bytes()
            .await
            .map_err(|err| anyhow::anyhow!("token: failed reading response body ({})", err))?;

        let now = Self::now_epoch_ms();
        if content_type.contains("application/json") {
            let value: serde_json::Value = serde_json::from_slice(&body)
                .map_err(|err| anyhow::anyhow!("token: invalid JSON response ({})", err))?;

            let token = value
                .get("access_token")
                .or_else(|| value.get("token"))
                .and_then(|field| field.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| anyhow::anyhow!("token: missing access_token in response"))?
                .to_string();

            let expires_at_epoch_ms = value
                .get("expires_at")
                .and_then(|field| field.as_i64())
                .unwrap_or_else(|| {
                    let expires_in_seconds = value
                        .get("expires_in")
                        .and_then(|field| field.as_i64())
                        .unwrap_or(EXTERNAL_TOKEN_DEFAULT_LIFETIME_MS / 1000);
                    now + (expires_in_seconds.max(1) * 1000)
                });

            return Ok(ExternalTokenCacheEntry {
                access_token: token,
                expires_at_epoch_ms,
            });
        }

        let token = String::from_utf8(body.to_vec())
            .map_err(|err| anyhow::anyhow!("token: non-UTF8 token response ({})", err))?
            .trim()
            .to_string();

        if token.is_empty() {
            return Err(anyhow::anyhow!("token: empty token response"));
        }

        Ok(ExternalTokenCacheEntry {
            access_token: token,
            expires_at_epoch_ms: now + EXTERNAL_TOKEN_DEFAULT_LIFETIME_MS,
        })
    }

    async fn get_external_access_token(
        &self,
        client: &reqwest::Client,
        token_endpoint: &str,
        token_api_key: &str,
    ) -> Result<String> {
        let now = Self::now_epoch_ms();
        if let Some(cached) = self.external_token_cache.lock().unwrap().as_ref().cloned() {
            if Self::is_token_reusable(&cached, now) {
                return Ok(cached.access_token);
            }
        }

        let fresh = self
            .fetch_external_access_token(client, token_endpoint, token_api_key)
            .await?;

        let token = fresh.access_token.clone();
        *self.external_token_cache.lock().unwrap() = Some(fresh);
        Ok(token)
    }

    pub(crate) fn normalize_external_synthesis_payload(
        content_type: Option<&str>,
        body: &[u8],
    ) -> Result<ExternalSynthesisResponse> {
        let content_type = content_type.unwrap_or("").to_ascii_lowercase();
        if content_type.starts_with("audio/") || content_type.contains("wav") {
            if body.is_empty() {
                return Err(anyhow::anyhow!("synthesis: empty audio payload"));
            }
            return Ok(ExternalSynthesisResponse::StreamWav(body.to_vec()));
        }

        let value: serde_json::Value = serde_json::from_slice(body)
            .map_err(|err| anyhow::anyhow!("synthesis: unsupported response payload ({})", err))?;

        let file_url = value
            .get("file_url")
            .or_else(|| value.get("audio_url"))
            .or_else(|| value.get("url"))
            .and_then(|field| field.as_str())
            .map(str::trim)
            .filter(|candidate| !candidate.is_empty())
            .ok_or_else(|| anyhow::anyhow!("synthesis: missing audio URL in response payload"))?
            .to_string();

        Ok(ExternalSynthesisResponse::FileUrl(file_url))
    }

    async fn synthesize_external_wav(
        &self,
        text: &str,
        tts_endpoint: &str,
        bearer_token: &str,
    ) -> Result<Vec<u8>> {
        let client = reqwest::Client::new();
        let response = client
            .post(tts_endpoint)
            .bearer_auth(bearer_token)
            .json(&serde_json::json!({ "text": text }))
            .send()
            .await
            .map_err(|err| anyhow::anyhow!("synthesis: request failed ({})", err))?;

        let status = response.status();
        if !status.is_success() {
            return Err(anyhow::anyhow!(
                "synthesis: upstream returned HTTP {}",
                status
            ));
        }

        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.to_string());

        let body = response
            .bytes()
            .await
            .map_err(|err| anyhow::anyhow!("synthesis: failed reading response ({})", err))?;

        match Self::normalize_external_synthesis_payload(content_type.as_deref(), &body)? {
            ExternalSynthesisResponse::StreamWav(bytes) => Ok(bytes),
            ExternalSynthesisResponse::FileUrl(url) => {
                let file_response = client
                    .get(url)
                    .bearer_auth(bearer_token)
                    .send()
                    .await
                    .map_err(|err| anyhow::anyhow!("synthesis: file download failed ({})", err))?;

                let file_status = file_response.status();
                if !file_status.is_success() {
                    return Err(anyhow::anyhow!(
                        "synthesis: file download returned HTTP {}",
                        file_status
                    ));
                }

                file_response
                    .bytes()
                    .await
                    .map(|bytes| bytes.to_vec())
                    .map_err(|err| anyhow::anyhow!("synthesis: failed reading downloaded audio ({})", err))
            }
        }
    }

    fn model_config_path(&self, model_id: &str) -> PathBuf {
        self.models_dir.join(model_id).join("model.onnx.json")
    }

    fn model_identity_marker_path(&self, model_id: &str) -> PathBuf {
        self.models_dir.join(model_id).join(".handy_model_id")
    }

    fn has_valid_model_identity_marker(&self, model_id: &str) -> bool {
        let marker_path = self.model_identity_marker_path(model_id);
        let marker_contents = match fs::read_to_string(marker_path) {
            Ok(contents) => contents,
            Err(_) => return false,
        };

        marker_contents.trim() == model_id
    }

    fn write_model_identity_marker(&self, model_id: &str) -> Result<()> {
        let marker_path = self.model_identity_marker_path(model_id);
        fs::write(marker_path, model_id)?;
        Ok(())
    }

    fn config_path_for_model_path(model_path: &std::path::Path) -> PathBuf {
        PathBuf::from(format!("{}.json", model_path.to_string_lossy()))
    }

    fn find_model_dir_for_id(&self, model_id: &str) -> Option<(String, PathBuf)> {
        let exact = self.models_dir.join(model_id);
        if exact.is_dir() {
            return Some((model_id.to_string(), exact));
        }

        let entries = fs::read_dir(&self.models_dir).ok()?;
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if !file_type.is_dir() {
                continue;
            }

            let dir_name = entry.file_name().to_string_lossy().to_string();
            if dir_name.eq_ignore_ascii_case(model_id) {
                return Some((dir_name, entry.path()));
            }
        }

        None
    }

    fn find_any_onnx_in_dir(&self, model_dir: &std::path::Path) -> Option<PathBuf> {
        let entries = fs::read_dir(model_dir).ok()?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("onnx"))
            {
                return Some(path);
            }
        }

        None
    }

    fn find_any_json_in_dir(&self, model_dir: &std::path::Path) -> Option<PathBuf> {
        let entries = fs::read_dir(model_dir).ok()?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            {
                return Some(path);
            }
        }

        None
    }

    fn resolve_model_config_file_path(&self, model_path: &std::path::Path) -> Option<PathBuf> {
        let default_path = Self::config_path_for_model_path(model_path);
        if default_path.exists() {
            return Some(default_path);
        }

        let model_dir = model_path.parent()?;
        self.find_any_json_in_dir(model_dir)
    }

    fn derive_model_config_download_url(model_url: &str) -> Result<String> {
        let mut parsed = reqwest::Url::parse(model_url)
            .map_err(|err| anyhow::anyhow!("Invalid TTS model URL '{}': {}", model_url, err))?;

        let path = parsed.path().to_string();
        let config_path = if path.ends_with(".onnx") {
            format!("{}.json", path)
        } else {
            format!("{}.onnx.json", path)
        };

        parsed.set_path(&config_path);
        Ok(parsed.to_string())
    }

    fn model_id_aliases(model_id: &str) -> &'static [&'static str] {
        match model_id {
            _ => &[],
        }
    }

    fn resolve_installed_model_file_path(&self, model_id: &str) -> Option<(String, PathBuf)> {
        if let Some((resolved_dir, model_dir)) = self.find_model_dir_for_id(model_id) {
            if !self.has_valid_model_identity_marker(&resolved_dir) {
                return None;
            }

            let direct = model_dir.join("model.onnx");
            if direct.exists() {
                return Some((resolved_dir, direct));
            }

            if let Some(path) = self.find_any_onnx_in_dir(&model_dir) {
                return Some((resolved_dir, path));
            }
        }

        for alias in Self::model_id_aliases(model_id) {
            if let Some((resolved_dir, model_dir)) = self.find_model_dir_for_id(alias) {
                if !self.has_valid_model_identity_marker(&resolved_dir) {
                    continue;
                }

                let alias_path = model_dir.join("model.onnx");
                if alias_path.exists() {
                    return Some((resolved_dir, alias_path));
                }

                if let Some(path) = self.find_any_onnx_in_dir(&model_dir) {
                    return Some((resolved_dir, path));
                }
            }
        }

        None
    }

    fn describe_models_dir(&self) -> String {
        let mut lines = vec![format!("models_dir={}", self.models_dir.display())];
        let entries = match fs::read_dir(&self.models_dir) {
            Ok(entries) => entries,
            Err(err) => {
                lines.push(format!("read_dir_error={}", err));
                return lines.join("; ");
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                let model_onnx = path.join("model.onnx");
                let marker = path.join(".handy_model_id");
                lines.push(format!(
                    "dir:{} model.onnx_exists={} marker_exists={}",
                    name,
                    model_onnx.exists(),
                    marker.exists()
                ));
            } else {
                lines.push(format!("file:{}", name));
            }
        }

        lines.join("; ")
    }

    fn piper_command_candidates(&self) -> Vec<String> {
        let mut candidates: Vec<String> = Vec::new();

        let bundled_binary_name = if cfg!(target_os = "windows") {
            "piper.exe"
        } else {
            "piper"
        };

        if let Ok(path) = self.app_handle.path().resolve(
            format!("resources/piper/{}", bundled_binary_name),
            tauri::path::BaseDirectory::Resource,
        ) {
            if path.exists() {
                candidates.push(path.to_string_lossy().to_string());
            }
        }

        if let Ok(path) = std::env::var("HANDY_PIPER_PATH") {
            let trimmed = path.trim();
            if !trimmed.is_empty() {
                candidates.push(trimmed.to_string());
            }
        }

        if let Ok(path) = std::env::var("PIPER_PATH") {
            let trimmed = path.trim();
            if !trimmed.is_empty() {
                candidates.push(trimmed.to_string());
            }
        }

        if let Ok(current_exe) = std::env::current_exe() {
            if let Some(parent) = current_exe.parent() {
                candidates.push(parent.join("piper.exe").to_string_lossy().to_string());
                candidates.push(parent.join("piper").to_string_lossy().to_string());
            }
        }

        candidates.push("piper".to_string());
        candidates.push("piper.exe".to_string());

        let mut unique: Vec<String> = Vec::new();
        for candidate in candidates {
            if !unique.iter().any(|existing| existing == &candidate) {
                unique.push(candidate);
            }
        }
        unique
    }

    fn emit_tts_error(&self, message: &str) {
        let _ = self
            .app_handle
            .emit("tts-error", serde_json::json!({ "message": message }));
    }

    fn validate_external_provider_preflight(
        &self,
        token_endpoint: Option<&str>,
        tts_endpoint: Option<&str>,
    ) -> Result<()> {
        let token_endpoint = token_endpoint
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "preflight: external TTS token endpoint is missing"
                )
            })?;

        let tts_endpoint = tts_endpoint
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| anyhow::anyhow!("preflight: external TTS endpoint is missing"))?;

        reqwest::Url::parse(token_endpoint)
            .map_err(|err| anyhow::anyhow!("preflight: invalid external token endpoint ({})", err))?;
        reqwest::Url::parse(tts_endpoint)
            .map_err(|err| anyhow::anyhow!("preflight: invalid external TTS endpoint ({})", err))?;

        let entry = keyring::Entry::new("handy.external_tts", "token_api_key")
            .map_err(|err| anyhow::anyhow!("preflight: cannot access secure token storage ({})", err))?;

        let key = entry
            .get_password()
            .map_err(|err| anyhow::anyhow!("preflight: external token API key is missing ({})", err))?;

        if key.trim().is_empty() {
            return Err(anyhow::anyhow!(
                "preflight: external token API key is missing"
            ));
        }

        Ok(())
    }

    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        let models_dir = app_handle
            .path()
            .app_data_dir()
            .map_err(|e| anyhow::anyhow!("Failed to get app data dir: {}", e))?
            .join("tts_models");

        if !models_dir.exists() {
            fs::create_dir_all(&models_dir)?;
        }

        let mut available_models = HashMap::new();
        available_models.insert(
            "piper-en-us-amy-low".to_string(),
            TtsModelInfo {
                id: "piper-en-us-amy-low".to_string(),
                display_name: "Piper English (US) Amy (Female)".to_string(),
                language: "en-US".to_string(),
                installed: false,
                downloading: false,
                partial_size: 0,
                download_url: Some(
                    "https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/amy/low/en_US-amy-low.onnx".to_string(),
                ),
            },
        );
        available_models.insert(
            "piper-en-us-joe-medium".to_string(),
            TtsModelInfo {
                id: "piper-en-us-joe-medium".to_string(),
                display_name: "Piper English (US) Joe (Male)".to_string(),
                language: "en-US".to_string(),
                installed: false,
                downloading: false,
                partial_size: 0,
                download_url: Some(
                    "https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/joe/medium/en_US-joe-medium.onnx".to_string(),
                ),
            },
        );

        let manager = Self {
            app_handle: app_handle.clone(),
            models_dir,
            available_models: Mutex::new(available_models),
            speaking_lock: Mutex::new(()),
            active_playback_request_id: Mutex::new(None),
            external_token_cache: Mutex::new(None),
            playback_request_counter: AtomicU64::new(1),
        };

        manager.update_download_status()?;

        Ok(Self {
            app_handle: manager.app_handle,
            models_dir: manager.models_dir,
            available_models: manager.available_models,
            speaking_lock: manager.speaking_lock,
            active_playback_request_id: manager.active_playback_request_id,
            external_token_cache: manager.external_token_cache,
            playback_request_counter: manager.playback_request_counter,
        })
    }

    pub(crate) fn next_playback_request_id(&self) -> String {
        let seq = self.playback_request_counter.fetch_add(1, Ordering::Relaxed);
        format!("tts-request-{}", seq)
    }

    pub fn get_available_models(&self) -> Vec<TtsModelInfo> {
        let models = self.available_models.lock().unwrap();
        let mut values: Vec<TtsModelInfo> = models.values().cloned().collect();
        values.sort_by(|a, b| a.display_name.cmp(&b.display_name));
        values
    }

    pub fn get_settings_state(&self) -> TtsSettingsState {
        let settings = get_settings(&self.app_handle);
        TtsSettingsState {
            tts_enabled: settings.tts_enabled,
            selected_model_id: settings.selected_tts_model,
            model_unload_timeout_seconds: settings.tts_model_unload_timeout,
        }
    }

    pub fn is_model_ready(&self, model_id: &str) -> bool {
        let model_path = self.model_file_path(model_id);
        let config_path = self.model_config_path(model_id);

        if model_path.exists()
            && config_path.exists()
            && self.has_valid_model_identity_marker(model_id)
        {
            return true;
        }

        Self::model_id_aliases(model_id).iter().any(|alias| {
            self.model_file_path(alias).exists()
                && self.model_config_path(alias).exists()
                && self.has_valid_model_identity_marker(alias)
        })
    }

    pub fn model_file_path(&self, model_id: &str) -> PathBuf {
        self.models_dir.join(model_id).join("model.onnx")
    }

    fn update_download_status(&self) -> Result<()> {
        let mut models = self.available_models.lock().unwrap();

        for model in models.values_mut() {
            let model_path = self.models_dir.join(&model.id).join("model.onnx");
            let config_path = self.model_config_path(&model.id);
            let partial_path = self.models_dir.join(format!("{}.partial", model.id));
            let marker_ok = self.has_valid_model_identity_marker(&model.id);

            model.installed = (model_path.exists() && config_path.exists() && marker_ok)
                || Self::model_id_aliases(&model.id)
                    .iter()
                    .any(|alias| {
                        self.model_file_path(alias).exists()
                            && self.model_config_path(alias).exists()
                            && self.has_valid_model_identity_marker(alias)
                    });
            model.downloading = false;
            model.partial_size = if partial_path.exists() {
                partial_path.metadata().map(|m| m.len()).unwrap_or(0)
            } else {
                0
            };
        }

        Ok(())
    }

    pub async fn download_model(&self, model_id: &str) -> Result<()> {
        let model_info = {
            let models = self.available_models.lock().unwrap();
            models.get(model_id).cloned()
        }
        .ok_or_else(|| anyhow::anyhow!("TTS model not found: {}", model_id))?;

        let url = model_info
            .download_url
            .ok_or_else(|| anyhow::anyhow!("No download URL configured for model"))?;

        let normalized_url = Self::normalize_model_download_url(&url)?;
        Self::validate_model_download_url(&normalized_url)?;

        let model_dir = self.models_dir.join(&model_info.id);
        if !model_dir.exists() {
            fs::create_dir_all(&model_dir)?;
        }

        let model_path = model_dir.join("model.onnx");
        let config_path = model_dir.join("model.onnx.json");
        let partial_path = self.models_dir.join(format!("{}.partial", model_info.id));
        let config_partial_path = self
            .models_dir
            .join(format!("{}.config.partial", model_info.id));

        let model_exists = model_path.exists();
        let config_exists = config_path.exists()
            || self
                .resolve_model_config_file_path(&model_path)
                .is_some_and(|resolved| resolved.exists());
        let identity_ok = self.has_valid_model_identity_marker(&model_info.id);
        let needs_repair = model_exists && config_exists && !identity_ok;

        if model_exists && config_exists && !needs_repair {
            self.update_download_status()?;
            return Ok(());
        }

        {
            let mut models = self.available_models.lock().unwrap();
            if let Some(model) = models.get_mut(model_id) {
                model.downloading = true;
            }
        }

        let _ = self.app_handle.emit(
            "tts-model-state-changed",
            serde_json::json!({"modelId": model_id, "state": "download_started"}),
        );

        let client = reqwest::Client::new();

        if !model_exists || needs_repair {
            let response = client.get(&normalized_url).send().await?;
            if !response.status().is_success() {
                return Err(anyhow::anyhow!(
                    "Failed to download TTS model: HTTP {}",
                    response.status()
                ));
            }

            let total_size = response.content_length().unwrap_or(0);
            let mut downloaded: u64 = 0;
            let mut file = File::create(&partial_path)?;
            let mut stream = response.bytes_stream();

            while let Some(chunk) = stream.next().await {
                let chunk = chunk?;
                file.write_all(&chunk)?;
                downloaded += chunk.len() as u64;

                let progress = Self::build_download_progress(model_id, downloaded, total_size);

                let _ = self.app_handle.emit("tts-download-progress", &progress);
            }

            if model_path.exists() {
                fs::remove_file(&model_path)?;
            }
            fs::rename(&partial_path, &model_path)?;
        }

        if !config_exists || needs_repair {
            let config_download_url = Self::derive_model_config_download_url(&normalized_url)?;
            Self::validate_model_download_url(&config_download_url)?;

            let response = client.get(&config_download_url).send().await?;
            if !response.status().is_success() {
                return Err(anyhow::anyhow!(
                    "Failed to download TTS model config: HTTP {} ({})",
                    response.status(),
                    config_download_url
                ));
            }

            let bytes = response.bytes().await?;
            fs::write(&config_partial_path, &bytes)?;
            if config_path.exists() {
                fs::remove_file(&config_path)?;
            }
            fs::rename(&config_partial_path, &config_path)?;
        }

        self.write_model_identity_marker(&model_info.id)?;

        self.update_download_status()?;

        let _ = self.app_handle.emit(
            "tts-model-state-changed",
            serde_json::json!({"modelId": model_id, "state": "download_completed"}),
        );

        Ok(())
    }

    pub(crate) fn normalize_model_download_url(url: &str) -> Result<String> {
        let mut parsed = reqwest::Url::parse(url)
            .map_err(|err| anyhow::anyhow!("Invalid TTS model URL '{}': {}", url, err))?;

        if parsed.host_str() == Some("huggingface.co") {
            let path = parsed.path().to_string();
            if path.contains("/blob/") {
                let normalized_path = path.replacen("/blob/", "/resolve/", 1);
                parsed.set_path(&normalized_path);
            }
        }

        Ok(parsed.to_string())
    }

    pub(crate) fn validate_model_download_url(url: &str) -> Result<()> {
        let parsed = reqwest::Url::parse(url)
            .map_err(|err| anyhow::anyhow!("Invalid TTS model URL '{}': {}", url, err))?;

        if parsed.scheme() != "https" {
            return Err(anyhow::anyhow!(
                "Untrusted TTS model URL scheme '{}', only https is allowed",
                parsed.scheme()
            ));
        }

        let Some(host) = parsed.host_str() else {
            return Err(anyhow::anyhow!("TTS model URL has no host: {}", url));
        };

        if !TRUSTED_TTS_DOWNLOAD_HOSTS.contains(&host) {
            return Err(anyhow::anyhow!(
                "Untrusted TTS model download host '{}', allowed hosts: {}",
                host,
                TRUSTED_TTS_DOWNLOAD_HOSTS.join(", ")
            ));
        }

        Ok(())
    }

    pub(crate) fn build_download_progress(
        model_id: &str,
        downloaded: u64,
        total: u64,
    ) -> TtsDownloadProgress {
        TtsDownloadProgress {
            model_id: model_id.to_string(),
            downloaded,
            total,
            percentage: if total > 0 {
                (downloaded as f64 / total as f64) * 100.0
            } else {
                0.0
            },
        }
    }

    fn enter_playback_queue(&self) -> MutexGuard<'_, ()> {
        self.speaking_lock.lock().unwrap()
    }

    pub fn speak(&self, text: &str) -> Result<()> {
        let _guard = self.enter_playback_queue();
        let settings = get_settings(&self.app_handle);

        let request_id = self.next_playback_request_id();
        self.begin_playback_request(&request_id);

        let _ = self.app_handle.emit(
            "tts-speaking-started",
            serde_json::json!({"playbackAttemptId": request_id}),
        );

        if !self.is_playback_request_active(&request_id) {
            self.finish_as_canceled(&request_id);
            return Ok(());
        }

        if matches!(settings.tts_provider_mode, TtsProviderMode::External) {
            self.validate_external_provider_preflight(
                settings.tts_external_token_endpoint.as_deref(),
                settings.tts_external_endpoint.as_deref(),
            )
            .inspect_err(|err| self.emit_tts_error(&err.to_string()))?;

            let token_endpoint = settings
                .tts_external_token_endpoint
                .as_deref()
                .map(str::trim)
                .unwrap_or_default();
            let tts_endpoint = settings
                .tts_external_endpoint
                .as_deref()
                .map(str::trim)
                .unwrap_or_default();

            let token_api_key = self.read_external_token_api_key()?;
            let external_wav = tauri::async_runtime::block_on(async {
                let client = reqwest::Client::new();
                let token = self
                    .get_external_access_token(&client, token_endpoint, &token_api_key)
                    .await?;
                self.synthesize_external_wav(text, tts_endpoint, &token).await
            })
            .inspect_err(|err| self.emit_tts_error(&err.to_string()))?;

            if !self.is_playback_request_active(&request_id) {
                self.finish_as_canceled(&request_id);
                return Ok(());
            }

            let temp_wav_path = std::env::temp_dir().join(format!(
                "handy-tts-external-{}.wav",
                chrono::Utc::now().timestamp_millis()
            ));
            fs::write(&temp_wav_path, &external_wav)
                .map_err(|err| anyhow::anyhow!("synthesis: failed writing temp WAV ({})", err))
                .inspect_err(|err| self.emit_tts_error(&err.to_string()))?;

            if !self.is_playback_request_active(&request_id) {
                let _ = fs::remove_file(&temp_wav_path);
                self.finish_as_canceled(&request_id);
                return Ok(());
            }

            if let Err(err) =
                self.play_audio_file(&temp_wav_path, settings.selected_output_device.clone(), 1.0)
            {
                let message = format!("playback: {}", err);
                self.emit_tts_error(&message);
                let _ = fs::remove_file(&temp_wav_path);
                self.complete_playback_request(&request_id);
                return Err(anyhow::anyhow!(message));
            }

            let _ = fs::remove_file(&temp_wav_path);
            self.complete_playback_request(&request_id);
            let _ = self.app_handle.emit("tts-speaking-finished", serde_json::json!({}));
            return Ok(());
        }

        if !settings.tts_enabled {
            debug!("TTS speak skipped: tts_enabled is false");
            self.complete_playback_request(&request_id);
            return Ok(());
        }

        let model_id = match settings.selected_tts_model {
            Some(model_id) => model_id.trim().to_string(),
            None => {
                let message = "preflight: no TTS model selected";
                self.emit_tts_error(message);
                self.complete_playback_request(&request_id);
                return Err(anyhow::anyhow!(message));
            }
        };

        if model_id.is_empty() {
            let message = "preflight: selected TTS model is empty";
            self.emit_tts_error(message);
            self.complete_playback_request(&request_id);
            return Err(anyhow::anyhow!(message));
        }

        let resolved_model = self.resolve_installed_model_file_path(&model_id);
        let Some((resolved_model_id, model_path)) = resolved_model else {
            let message = format!(
                "preflight: selected TTS model is unavailable or stale at {} (re-download the selected voice) ({})",
                self.model_file_path(&model_id).display(),
                self.describe_models_dir()
            );
            self.emit_tts_error(&message);
            self.complete_playback_request(&request_id);
            return Err(anyhow::anyhow!(message));
        };

        if resolved_model_id != model_id {
            debug!(
                "Resolved TTS model alias: selected={} resolved={} path={}",
                model_id,
                resolved_model_id,
                model_path.display()
            );
        }

        let Some(model_config_path) = self.resolve_model_config_file_path(&model_path) else {
            let message = format!(
                "preflight: TTS model config file not found for {} (expected {})",
                model_path.display(),
                Self::config_path_for_model_path(&model_path).display()
            );
            self.emit_tts_error(&message);
            self.complete_playback_request(&request_id);
            return Err(anyhow::anyhow!(message));
        };

        let temp_wav_path = std::env::temp_dir().join(format!(
            "handy-tts-{}.wav",
            chrono::Utc::now().timestamp_millis()
        ));

        if let Err(err) = self.run_piper_to_wav(text, &model_path, &model_config_path, &temp_wav_path)
        {
            self.emit_tts_error(&err.to_string());
            let _ = fs::remove_file(&temp_wav_path);
            self.complete_playback_request(&request_id);
            return Err(err);
        }

        match fs::metadata(&temp_wav_path) {
            Ok(metadata) if metadata.len() > 0 => {
                debug!(
                    "TTS synthesis succeeded: wav_path={} size_bytes={}",
                    temp_wav_path.display(),
                    metadata.len()
                );
            }
            Ok(_) => {
                let message = format!(
                    "synthesis: generated WAV is empty at {}",
                    temp_wav_path.display()
                );
                self.emit_tts_error(&message);
                let _ = fs::remove_file(&temp_wav_path);
                self.complete_playback_request(&request_id);
                return Err(anyhow::anyhow!(message));
            }
            Err(err) => {
                let message = format!(
                    "synthesis: failed to inspect generated WAV at {} ({})",
                    temp_wav_path.display(),
                    err
                );
                self.emit_tts_error(&message);
                let _ = fs::remove_file(&temp_wav_path);
                self.complete_playback_request(&request_id);
                return Err(anyhow::anyhow!(message));
            }
        }

        if !self.is_playback_request_active(&request_id) {
            let _ = fs::remove_file(&temp_wav_path);
            self.finish_as_canceled(&request_id);
            return Ok(());
        }

        if let Err(err) = self.play_audio_file(&temp_wav_path, settings.selected_output_device.clone(), 1.0)
        {
            let message = format!("playback: {}", err);
            self.emit_tts_error(&message);
            let _ = fs::remove_file(&temp_wav_path);
            self.complete_playback_request(&request_id);
            return Err(anyhow::anyhow!(message));
        }

        let _ = fs::remove_file(&temp_wav_path);
        self.complete_playback_request(&request_id);

        let _ = self.app_handle.emit("tts-speaking-finished", serde_json::json!({}));

        Ok(())
    }

    fn run_piper_to_wav(
        &self,
        text: &str,
        model_path: &PathBuf,
        model_config_path: &PathBuf,
        wav_path: &PathBuf,
    ) -> Result<()> {
        let candidates = self.piper_command_candidates();
        Self::run_piper_cli_to_wav_with_candidates(
            text,
            model_path,
            model_config_path,
            wav_path,
            &candidates,
        )
    }

    #[cfg(test)]
    pub(crate) fn run_piper_cli_to_wav(
        text: &str,
        model_path: &PathBuf,
        model_config_path: &PathBuf,
        wav_path: &PathBuf,
    ) -> Result<()> {
        let candidates = vec!["piper".to_string(), "piper.exe".to_string()];
        Self::run_piper_cli_to_wav_with_candidates(
            text,
            model_path,
            model_config_path,
            wav_path,
            &candidates,
        )
    }

    fn run_piper_cli_to_wav_with_candidates(
        text: &str,
        model_path: &PathBuf,
        model_config_path: &PathBuf,
        wav_path: &PathBuf,
        candidates: &[String],
    ) -> Result<()> {
        let mut spawn_errors: Vec<String> = Vec::new();

        for candidate in candidates {
            let mut command = Command::new(candidate);
            command
                .arg("--model")
                .arg(model_path)
                .arg("--config")
                .arg(model_config_path)
                .arg("--output_file")
                .arg(wav_path)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());

            #[cfg(target_os = "windows")]
            {
                command.creation_flags(0x08000000);
            }

            let mut child = match command.spawn() {
                Ok(child) => child,
                Err(err) => {
                    spawn_errors.push(format!("{} ({})", candidate, err));
                    continue;
                }
            };

            if let Some(stdin) = child.stdin.as_mut() {
                stdin.write_all(text.as_bytes())?;
            }

            let output = child.wait_with_output()?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                let stderr_message = if stderr.is_empty() {
                    "no stderr output".to_string()
                } else {
                    stderr
                };
                return Err(anyhow::anyhow!(
                    "synthesis: Piper command '{}' failed with status {:?} ({})",
                    candidate,
                    output.status.code(),
                    stderr_message
                ));
            }

            if !wav_path.exists() {
                return Err(anyhow::anyhow!(
                    "synthesis: Piper command '{}' succeeded but no WAV file was produced at {}",
                    candidate,
                    wav_path.display()
                ));
            }

            return Ok(());
        }

        Err(anyhow::anyhow!(
            "synthesis: Piper executable not found. Tried [{}]. Set HANDY_PIPER_PATH (or PIPER_PATH) to your piper executable path.",
            candidates.join(", ")
        ))
    }

    fn play_audio_file(
        &self,
        path: &std::path::Path,
        selected_device: Option<String>,
        volume: f32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let stream_builder = if let Some(device_name) = selected_device {
            if device_name == "Default" {
                OutputStreamBuilder::from_default_device()?
            } else {
                let host = crate::audio_toolkit::get_cpal_host();
                let devices = host.output_devices()?;

                let mut found_device = None;
                for device in devices {
                    if device.name()? == device_name {
                        found_device = Some(device);
                        break;
                    }
                }

                match found_device {
                    Some(device) => OutputStreamBuilder::from_device(device)?,
                    None => {
                        warn!("Output device '{}' not found, using default", device_name);
                        OutputStreamBuilder::from_default_device()?
                    }
                }
            }
        } else {
            debug!("Using default output device for TTS playback");
            OutputStreamBuilder::from_default_device()?
        };

        let stream_handle = stream_builder.open_stream()?;
        let mixer = stream_handle.mixer();

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let sink = rodio::play(mixer, reader)?;
        sink.set_volume(volume);
        sink.sleep_until_end();

        Ok(())
    }
}
