use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEventInput, TelemetryOutcome, TelemetryStage,
};
use crate::settings::{get_settings, TtsProviderMode};
use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait};
use futures_util::StreamExt;
use log::{debug, warn};
use rodio::OutputStreamBuilder;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{BufReader, Write};
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager};
use zeroize::Zeroize;

const TRUSTED_TTS_DOWNLOAD_HOSTS: [&str; 2] = ["blob.handy.computer", "huggingface.co"];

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
#[allow(dead_code)]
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
#[allow(dead_code)]
pub struct TtsPlaybackRequest {
    pub request_id: String,
    pub text: String,
    pub status: TtsPlaybackRequestStatus,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum ExternalSynthesisResponse {
    StreamWav(Vec<u8>),
    FileUrl(String),
}

#[derive(Debug, Clone)]
struct QaQuestionAudioPrefetchJob {
    cache_key: String,
    question: String,
}

pub struct TtsManager {
    app_handle: AppHandle,
    models_dir: PathBuf,
    available_models: Mutex<HashMap<String, TtsModelInfo>>,
    speaking_lock: Mutex<()>,
    active_playback_request_id: Mutex<Option<String>>,
    playback_cancel_generation: AtomicU64,
    playback_request_counter: AtomicU64,
    qa_audio_cache_dir: PathBuf,
    qa_prefetch_queue: Mutex<VecDeque<QaQuestionAudioPrefetchJob>>,
    qa_prefetch_in_progress: Mutex<HashSet<String>>,
    qa_prefetch_delete_after_complete: Mutex<HashSet<String>>,
    qa_prefetch_worker_active: AtomicBool,
    key_service: Arc<crate::managers::key_service::KeyService>,
    qa_manager: Arc<crate::managers::qa::QAManager>,


}

impl TtsManager {
    pub(crate) fn is_request_canceled(active_request_id: Option<&str>, request_id: &str) -> bool {
        active_request_id != Some(request_id)
    }

    fn read_external_api_key(&self, api_key: Option<&str>) -> Result<String> {
        let trimmed = api_key
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| anyhow::anyhow!("preflight: external API key is missing"))?;

        if trimmed.is_empty() {
            return Err(anyhow::anyhow!("preflight: external API key is missing"));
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
        self.signal_playback_cancel();
        let _ = self.app_handle.emit(
            "tts-playback-canceled",
            serde_json::json!({ "requestId": request_id }),
        );
    }

    fn signal_playback_cancel(&self) {
        self.playback_cancel_generation
            .fetch_add(1, Ordering::SeqCst);
    }

    pub fn cancel_in_flight_playback(&self) {
        let canceled = {
            let mut active = self.active_playback_request_id.lock().unwrap();
            active.take()
        };

        self.signal_playback_cancel();

        if let Some(request_id) = canceled {
            let _ = self.app_handle.emit(
                "tts-playback-canceled",
                serde_json::json!({ "requestId": request_id }),
            );
        }
    }

    pub fn cancel_in_flight_playback_for_provider_switch(&self) {
        self.cancel_in_flight_playback();
    }

    pub(crate) fn normalize_external_synthesis_payload(
        content_type: Option<&str>,
        body: &[u8],
    ) -> Result<ExternalSynthesisResponse> {
        let content_type = content_type.unwrap_or("").to_ascii_lowercase();
        let is_audio_content_type = content_type.starts_with("audio/")
            || content_type.contains("wav")
            || content_type.contains("octet-stream");

        if is_audio_content_type {
            if body.is_empty() {
                return Err(anyhow::anyhow!("synthesis: empty audio payload"));
            }
            return Ok(ExternalSynthesisResponse::StreamWav(body.to_vec()));
        }

        if body.is_empty() {
            return Err(anyhow::anyhow!(
                "synthesis: empty response payload (content-type: {})",
                if content_type.is_empty() {
                    "<missing>"
                } else {
                    content_type.as_str()
                }
            ));
        }

        if body.len() >= 4 && &body[..4] == b"RIFF" {
            return Ok(ExternalSynthesisResponse::StreamWav(body.to_vec()));
        }

        if let Ok(text_body) = std::str::from_utf8(body) {
            let trimmed = text_body.trim();
            if trimmed.is_empty() {
                return Err(anyhow::anyhow!("synthesis: empty response payload"));
            }

            if let Ok(url) = reqwest::Url::parse(trimmed) {
                if matches!(url.scheme(), "http" | "https") {
                    return Ok(ExternalSynthesisResponse::FileUrl(trimmed.to_string()));
                }
            }

            if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
                let file_url = value
                    .as_str()
                    .or_else(|| {
                        value
                            .get("file_url")
                            .or_else(|| value.get("audio_url"))
                            .or_else(|| value.get("url"))
                            .or_else(|| value.get("data").and_then(|data| data.get("file_url")))
                            .or_else(|| value.get("data").and_then(|data| data.get("audio_url")))
                            .or_else(|| value.get("data").and_then(|data| data.get("url")))
                            .and_then(|field| field.as_str())
                    })
                    .map(str::trim)
                    .filter(|candidate| !candidate.is_empty())
                    .ok_or_else(|| {
                        anyhow::anyhow!("synthesis: missing audio URL in response payload")
                    })?
                    .to_string();

                return Ok(ExternalSynthesisResponse::FileUrl(file_url));
            }
        }

        let value: serde_json::Value = serde_json::from_slice(body)
            .map_err(|err| anyhow::anyhow!("synthesis: unsupported response payload ({})", err))?;

        let file_url = value
            .as_str()
            .or_else(|| {
                value
                    .get("file_url")
                    .or_else(|| value.get("audio_url"))
                    .or_else(|| value.get("url"))
                    .or_else(|| value.get("data").and_then(|data| data.get("file_url")))
                    .or_else(|| value.get("data").and_then(|data| data.get("audio_url")))
                    .or_else(|| value.get("data").and_then(|data| data.get("url")))
                    .and_then(|field| field.as_str())
            })
            .map(str::trim)
            .filter(|candidate| !candidate.is_empty())
            .ok_or_else(|| anyhow::anyhow!("synthesis: missing audio URL in response payload"))?
            .to_string();

        Ok(ExternalSynthesisResponse::FileUrl(file_url))
    }

    pub(crate) fn is_azure_speech_tts_endpoint(tts_endpoint: &str) -> bool {
        let Ok(url) = reqwest::Url::parse(tts_endpoint) else {
            return false;
        };

        let host = url.host_str().unwrap_or("").to_ascii_lowercase();
        if !host.contains("tts.speech.microsoft.com") {
            return false;
        }

        let path = url.path().to_ascii_lowercase();
        path.contains("/cognitiveservices/v1")
    }

    pub(crate) fn build_azure_tts_ssml(text: &str, voice_name: Option<&str>) -> String {
        let escaped = text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;");

        let selected_voice = voice_name
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("en-US-Ava:DragonHDLatestNeural");

        format!(
            "<speak version='1.0' xml:lang='en-US'><voice xml:lang='en-US' xml:gender='Male' name='{}'>{}</voice></speak>",
            selected_voice,
            escaped,
        )
    }

    async fn synthesize_external_wav(
        &self,
        text: &str,
        tts_endpoint: &str,
        api_key: &str,
        voice_name: Option<&str>,
    ) -> Result<Vec<u8>> {
        let client = reqwest::Client::new();
        let request = if Self::is_azure_speech_tts_endpoint(tts_endpoint) {
            let ssml = Self::build_azure_tts_ssml(text, voice_name);
            client
                .post(tts_endpoint)
                .header("Ocp-Apim-Subscription-Key", api_key)
                .header(reqwest::header::CONTENT_TYPE, "application/ssml+xml")
                .header("X-Microsoft-OutputFormat", "riff-24khz-16bit-mono-pcm")
                .header(reqwest::header::USER_AGENT, "handy-tts")
                .body(ssml)
        } else {
            let mut payload = serde_json::Map::new();
            payload.insert(
                "text".to_string(),
                serde_json::Value::String(text.to_string()),
            );

            if let Some(selected_voice) =
                voice_name.map(str::trim).filter(|value| !value.is_empty())
            {
                payload.insert(
                    "voiceName".to_string(),
                    serde_json::Value::String(selected_voice.to_string()),
                );
            }

            client
                .post(tts_endpoint)
                .header("x-api-key", api_key)
                .json(&serde_json::Value::Object(payload))
        };

        let response = request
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
                let file_response =
                    client.get(url).send().await.map_err(|err| {
                        anyhow::anyhow!("synthesis: file download failed ({})", err)
                    })?;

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
                    .map_err(|err| {
                        anyhow::anyhow!("synthesis: failed reading downloaded audio ({})", err)
                    })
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
        self.emit_tts_telemetry(
            TelemetryOutcome::Error,
            DebugLogSeverity::Error,
            message,
            None,
        );
    }

    fn emit_tts_telemetry(
        &self,
        outcome: TelemetryOutcome,
        level: DebugLogSeverity,
        message: &str,
        duration_ms: Option<u64>,
    ) {
        if let Some(debug_logs_manager) = self.app_handle.try_state::<Arc<DebugLogsManager>>() {
            let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                level,
                event: "tts.lifecycle".to_string(),
                stage: TelemetryStage::Tts,
                outcome,
                tag: "operational.audio".to_string(),
                message: message.to_string(),
                source: Some("tts.manager".to_string()),
                context: None,
                session_id: None,
                entity_ids: None,
                duration_ms,
                error: None,
                safe_context: None,
            });
        }
    }

    fn build_qa_audio_cache_key(thread_id: &str, question: &str) -> String {
        let normalized = format!("{}::{}", thread_id.trim(), question.trim());
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        normalized.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }

    fn qa_audio_cache_path_for_key(&self, cache_key: &str) -> PathBuf {
        self.qa_audio_cache_dir.join(format!("{}.bpaud", cache_key))
    }

    fn mark_qa_audio_in_progress(&self, cache_key: &str) -> bool {
        let mut state = self.qa_prefetch_in_progress.lock().unwrap();
        state.insert(cache_key.to_string())
    }

    fn clear_qa_audio_in_progress(&self, cache_key: &str) {
        let mut state = self.qa_prefetch_in_progress.lock().unwrap();
        state.remove(cache_key);
    }

    fn is_qa_audio_in_progress_key(&self, cache_key: &str) -> bool {
        self.qa_prefetch_in_progress
            .lock()
            .unwrap()
            .contains(cache_key)
    }

    fn wait_for_qa_audio_ready(&self, cache_key: &str, timeout_ms: u64) -> bool {
        let start = std::time::Instant::now();
        let path = self.qa_audio_cache_path_for_key(cache_key);

        while start.elapsed().as_millis() < timeout_ms as u128 {
            if path.exists() {
                return true;
            }

            if !self.is_qa_audio_in_progress_key(cache_key) {
                return path.exists();
            }

            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        path.exists()
    }

    async fn synthesize_external_question_audio_for_prefetch(
        &self,
        question: &str,
    ) -> Result<Vec<u8>> {
        let settings = get_settings(&self.app_handle);
        if !matches!(settings.tts_provider_mode, TtsProviderMode::External) {
            return Err(anyhow::anyhow!(
                "prefetch: external provider mode is not active"
            ));
        }

        self.validate_external_provider_preflight(
            settings.tts_external_endpoint.as_deref(),
            crate::settings::get_tts_api_key(&self.app_handle).as_deref(),
        )?; 

        let endpoint = settings
            .tts_external_endpoint
            .as_deref()
            .map(str::trim)
            .unwrap_or_default();
        let voice_name = settings.tts_external_voice_name.as_deref();



        let api_key = self.read_external_api_key(
            crate::settings::get_tts_api_key(&self.app_handle).as_deref()
        )?;



        self.synthesize_external_wav(question, endpoint, &api_key, voice_name)
            .await
    }

    fn start_qa_prefetch_worker(self: &Arc<Self>) {
        if self
            .qa_prefetch_worker_active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }

        let manager = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            manager.run_qa_prefetch_worker().await;
        });
    }

    async fn run_qa_prefetch_worker(self: Arc<Self>) {
        loop {
            let next_job = {
                let mut queue = self.qa_prefetch_queue.lock().unwrap();
                queue.pop_front()
            };

            let Some(job) = next_job else {
                break;
            };

            let cache_path = self.qa_audio_cache_path_for_key(&job.cache_key);
            if cache_path.exists() {
                continue;
            }

            if !self.mark_qa_audio_in_progress(&job.cache_key) {
                continue;
            }

            let synthesis_result = self
                .synthesize_external_question_audio_for_prefetch(&job.question)
                .await;






                if let Ok(bytes) = synthesis_result {
                    if let Ok((mut plaintext_dek, wrapped_dek)) = self.key_service.generate_wrapped_dek() {
                        if let Ok(encrypted) = crate::managers::recording_crypto::encrypt_recording(
                            &bytes, &plaintext_dek, 1u16, &job.cache_key,
                        ) {
                            plaintext_dek.zeroize();
                            let tmp_path = cache_path.with_extension("bpaud.tmp");
                            if fs::write(&tmp_path, &encrypted).is_ok() {
                                let _ = fs::rename(&tmp_path, &cache_path);
                                let _ = self.qa_manager.store_qa_audio_wrapped_dek(&job.cache_key, &wrapped_dek);
                            }
                        }
                    }
                }






            self.clear_qa_audio_in_progress(&job.cache_key);

            let should_delete = self
                .qa_prefetch_delete_after_complete
                .lock()
                .unwrap()
                .remove(&job.cache_key);
            if should_delete {
                let _ = fs::remove_file(&cache_path);
            }
        }

        self.qa_prefetch_worker_active
            .store(false, Ordering::SeqCst);

        if !self.qa_prefetch_queue.lock().unwrap().is_empty() {
            self.start_qa_prefetch_worker();
        }
    }

    pub fn enqueue_question_audio_prefetch(self: &Arc<Self>, thread_id: &str, question: &str) {
        let trimmed = question.trim();
        if trimmed.is_empty() {
            return;
        }

        let cache_key = Self::build_qa_audio_cache_key(thread_id, trimmed);
        let cache_path = self.qa_audio_cache_path_for_key(&cache_key);
        if cache_path.exists() || self.is_qa_audio_in_progress_key(&cache_key) {
            return;
        }

        {
            let mut queue = self.qa_prefetch_queue.lock().unwrap();
            if queue.iter().any(|job| job.cache_key == cache_key) {
                return;
            }

            queue.push_back(QaQuestionAudioPrefetchJob {
                cache_key,
                question: trimmed.to_string(),
            });
        }

        self.start_qa_prefetch_worker();
    }

    pub fn speak_cached_or_fetch_question(
        self: &Arc<Self>,
        thread_id: &str,
        question: &str,
    ) -> Result<()> {
        let settings = get_settings(&self.app_handle);
        if !settings.tts_enabled {
            debug!("TTS question playback skipped: tts_enabled is false");
            return Ok(());
        }

        if !matches!(settings.tts_provider_mode, TtsProviderMode::External) {
            return self.speak(question);
        }

        let trimmed = question.trim();
        if trimmed.is_empty() {
            return Ok(());
        }

        let _guard = self.enter_playback_queue();
        let cache_key = Self::build_qa_audio_cache_key(thread_id, trimmed);
        let cache_path = self.qa_audio_cache_path_for_key(&cache_key);

        if !cache_path.exists() {
            if self.is_qa_audio_in_progress_key(&cache_key) {
                let _ = self.wait_for_qa_audio_ready(&cache_key, 20_000);
            }

            if !cache_path.exists() {
                if self.mark_qa_audio_in_progress(&cache_key) {
                    let synthesis_result = tauri::async_runtime::block_on(async {
                        self.synthesize_external_question_audio_for_prefetch(trimmed)
                            .await
                    });
                    self.clear_qa_audio_in_progress(&cache_key);








                    let bytes = synthesis_result?;
                    if let Ok((mut plaintext_dek, wrapped_dek)) = self.key_service.generate_wrapped_dek() {
                        if let Ok(encrypted) = crate::managers::recording_crypto::encrypt_recording(
                            &bytes, &plaintext_dek, 1u16, &cache_key,
                        ) {
                            plaintext_dek.zeroize();
                            let tmp_path = cache_path.with_extension("bpaud.tmp");
                            fs::write(&tmp_path, &encrypted).map_err(|err| {
                                anyhow::anyhow!("synthesis: failed writing cached question WAV ({})", err)
                            })?;
                            fs::rename(&tmp_path, &cache_path).map_err(|err| {
                                anyhow::anyhow!("synthesis: failed renaming cached question WAV ({})", err)
                            })?;
                            let _ = self.qa_manager.store_qa_audio_wrapped_dek(&cache_key, &wrapped_dek);
                        }
                    }

                } else {
                    let _ = self.wait_for_qa_audio_ready(&cache_key, 20_000);
                }
            }
        }

        if !cache_path.exists() {
            return Err(anyhow::anyhow!(
                "synthesis: question audio unavailable after prefetch"
            ));
        }

       // Decrypt the cached audio before playback
        let encrypted = fs::read(&cache_path)
        .map_err(|err| anyhow::anyhow!("playback: failed reading cached audio ({})", err))?;

        let wrapped_dek = self.qa_manager
        .get_qa_audio_wrapped_dek(&cache_key)
        .map_err(|err| anyhow::anyhow!("playback: failed getting wrapped DEK ({})", err))?
        .ok_or_else(|| anyhow::anyhow!("playback: no DEK found for cache key"))?;

        let dek = self.key_service.unwrap_dek(&wrapped_dek)
        .map_err(|err| anyhow::anyhow!("playback: failed unwrapping DEK ({:?})", err))?;

        let wav_bytes = crate::managers::recording_crypto::decrypt_recording(&encrypted, &dek, &cache_key)
        .map_err(|err| anyhow::anyhow!("playback: failed decrypting cached audio ({:?})", err))?;

        let tmp_path = std::env::temp_dir().join(format!("handy-tts-qa-{}.wav", cache_key));
        fs::write(&tmp_path, &wav_bytes)
        .map_err(|err| anyhow::anyhow!("playback: failed writing temp WAV ({})", err))?;

        let result = self.play_audio_file(&tmp_path, settings.selected_output_device, 1.0)
        .map_err(|err| anyhow::anyhow!("playback: {}", err));
        let _ = fs::remove_file(&tmp_path);
        result






















    }

    pub fn delete_question_audio_cache(&self, thread_id: &str, question: &str) {
        let trimmed = question.trim();
        if trimmed.is_empty() {
            return;
        }

        let cache_key = Self::build_qa_audio_cache_key(thread_id, trimmed);
        let cache_path = self.qa_audio_cache_path_for_key(&cache_key);

        {
            let mut queue = self.qa_prefetch_queue.lock().unwrap();
            queue.retain(|job| job.cache_key != cache_key);
        }

        if self.is_qa_audio_in_progress_key(&cache_key) {
            self.qa_prefetch_delete_after_complete
                .lock()
                .unwrap()
                .insert(cache_key.clone());
        }

        let _ = fs::remove_file(cache_path);
    }

    fn validate_external_provider_preflight(
        &self,
        tts_endpoint: Option<&str>,
        api_key: Option<&str>,
    ) -> Result<()> {
        let tts_endpoint = tts_endpoint
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| anyhow::anyhow!("preflight: external TTS endpoint is missing"))?;

        reqwest::Url::parse(tts_endpoint)
            .map_err(|err| anyhow::anyhow!("preflight: invalid external TTS endpoint ({})", err))?;

        let key = api_key.map(str::trim).filter(|value| !value.is_empty());

        if key.is_none() {
            return Err(anyhow::anyhow!("preflight: external API key is missing"));
        }

        Ok(())
    }

    pub fn new(app_handle: &AppHandle, key_service: Arc<crate::managers::key_service::KeyService>, qa_manager: Arc<crate::managers::qa::QAManager>) -> Result<Self> {
        let app_data_dir = app_handle
            .path()
            .app_data_dir()
            .map_err(|e| anyhow::anyhow!("Failed to get app data dir: {}", e))?;
        let models_dir = app_data_dir.join("tts_models");
        let qa_audio_cache_dir = app_data_dir.join("qa_question_audio_cache");

        if !models_dir.exists() {
            fs::create_dir_all(&models_dir)?;
        }

        if !qa_audio_cache_dir.exists() {
            fs::create_dir_all(&qa_audio_cache_dir)?;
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
            playback_cancel_generation: AtomicU64::new(0),
            playback_request_counter: AtomicU64::new(1),
            qa_audio_cache_dir,
            qa_prefetch_queue: Mutex::new(VecDeque::new()),
            qa_prefetch_in_progress: Mutex::new(HashSet::new()),
            qa_prefetch_delete_after_complete: Mutex::new(HashSet::new()),
            qa_prefetch_worker_active: AtomicBool::new(false),
            key_service: key_service.clone(),
            qa_manager: qa_manager.clone(),
        };

        manager.update_download_status()?;

        Ok(Self {
            app_handle: manager.app_handle,
            models_dir: manager.models_dir,
            available_models: manager.available_models,
            speaking_lock: manager.speaking_lock,
            active_playback_request_id: manager.active_playback_request_id,
            playback_cancel_generation: manager.playback_cancel_generation,
            playback_request_counter: manager.playback_request_counter,
            qa_audio_cache_dir: manager.qa_audio_cache_dir,
            qa_prefetch_queue: manager.qa_prefetch_queue,
            qa_prefetch_in_progress: manager.qa_prefetch_in_progress,
            qa_prefetch_delete_after_complete: manager.qa_prefetch_delete_after_complete,
            qa_prefetch_worker_active: manager.qa_prefetch_worker_active,
            key_service: manager.key_service, 
            qa_manager: manager.qa_manager, 
        })
    }

    pub(crate) fn next_playback_request_id(&self) -> String {
        let seq = self
            .playback_request_counter
            .fetch_add(1, Ordering::Relaxed);
        format!("tts-request-{}", seq)
    }

    #[allow(dead_code)]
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
                || Self::model_id_aliases(&model.id).iter().any(|alias| {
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
        self.emit_tts_telemetry(
            TelemetryOutcome::Started,
            DebugLogSeverity::Info,
            "TTS model download started",
            None,
        );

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

        self.emit_tts_telemetry(
            TelemetryOutcome::Success,
            DebugLogSeverity::Info,
            "TTS model download completed",
            None,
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
        let started_at = std::time::Instant::now();
        self.emit_tts_telemetry(
            TelemetryOutcome::Started,
            DebugLogSeverity::Info,
            "TTS playback started",
            None,
        );

        let request_id = self.next_playback_request_id();
        self.begin_playback_request(&request_id);

        let _ = self.app_handle.emit(
            "tts-speaking-started",
            serde_json::json!({"playbackAttemptId": request_id}),
        );

        if !self.is_playback_request_active(&request_id) {
            self.finish_as_canceled(&request_id);
            self.emit_tts_telemetry(
                TelemetryOutcome::Cancelled,
                DebugLogSeverity::Warn,
                "TTS playback canceled before synthesis",
                None,
            );
            return Ok(());
        }

        if matches!(settings.tts_provider_mode, TtsProviderMode::External) {
            self.validate_external_provider_preflight(
                settings.tts_external_endpoint.as_deref(),
                crate::settings::get_tts_api_key(&self.app_handle).as_deref(),
            )
            .inspect_err(|err| self.emit_tts_error(&err.to_string()))?;

            let tts_endpoint = settings
                .tts_external_endpoint
                .as_deref()
                .map(str::trim)
                .unwrap_or_default();
            let voice_name = settings.tts_external_voice_name.as_deref();

            let api_key =
                self.read_external_api_key(crate::settings::get_tts_api_key(&self.app_handle).as_deref())?;


            let external_wav = tauri::async_runtime::block_on(async {
                self.synthesize_external_wav(text, tts_endpoint, &api_key, voice_name)
                    .await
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
            let _ = self
                .app_handle
                .emit("tts-speaking-finished", serde_json::json!({}));
            self.emit_tts_telemetry(
                TelemetryOutcome::Success,
                DebugLogSeverity::Info,
                "TTS playback completed",
                Some(started_at.elapsed().as_millis() as u64),
            );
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

        if let Err(err) =
            self.run_piper_to_wav(text, &model_path, &model_config_path, &temp_wav_path)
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

        let _ = self
            .app_handle
            .emit("tts-speaking-finished", serde_json::json!({}));

        self.emit_tts_telemetry(
            TelemetryOutcome::Success,
            DebugLogSeverity::Info,
            "TTS playback completed",
            Some(started_at.elapsed().as_millis() as u64),
        );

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

            let candidate_path = PathBuf::from(candidate);
            if let Some(parent) = candidate_path.parent() {
                let espeak_data = parent.join("espeak-ng-data");
                if espeak_data.exists() {
                    command.current_dir(parent);
                    command.env("PIPER_ESPEAK_DATA", espeak_data);
                }
            }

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
            "synthesis: Piper executable not found or could not start. Tried [{}]. Details: [{}]. Set HANDY_PIPER_PATH (or PIPER_PATH) to your piper executable path.",
            candidates.join(", "),
            spawn_errors.join("; ")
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

        let playback_generation = self.playback_cancel_generation.load(Ordering::SeqCst);
        while !sink.empty() {
            if self.playback_cancel_generation.load(Ordering::SeqCst) != playback_generation {
                sink.stop();
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }

        Ok(())
    }
}
