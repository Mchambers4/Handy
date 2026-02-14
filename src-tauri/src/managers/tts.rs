use crate::settings::get_settings;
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
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager};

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

pub struct TtsManager {
    app_handle: AppHandle,
    models_dir: PathBuf,
    available_models: Mutex<HashMap<String, TtsModelInfo>>,
    speaking_lock: Mutex<()>,
}

impl TtsManager {
    fn piper_command_candidates() -> Vec<String> {
        let mut candidates: Vec<String> = Vec::new();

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
                display_name: "Piper English (US) Amy".to_string(),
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
        };

        manager.update_download_status()?;

        Ok(Self {
            app_handle: manager.app_handle,
            models_dir: manager.models_dir,
            available_models: manager.available_models,
            speaking_lock: manager.speaking_lock,
        })
    }

    pub fn get_available_models(&self) -> Vec<TtsModelInfo> {
        let models = self.available_models.lock().unwrap();
        models.values().cloned().collect()
    }

    pub fn get_settings_state(&self) -> TtsSettingsState {
        let settings = get_settings(&self.app_handle);
        TtsSettingsState {
            tts_enabled: settings.tts_enabled,
            selected_model_id: settings.selected_tts_model,
            model_unload_timeout_seconds: settings.tts_model_unload_timeout,
        }
    }

    pub fn model_file_path(&self, model_id: &str) -> PathBuf {
        self.models_dir.join(model_id).join("model.onnx")
    }

    fn update_download_status(&self) -> Result<()> {
        let mut models = self.available_models.lock().unwrap();

        for model in models.values_mut() {
            let model_path = self.models_dir.join(&model.id).join("model.onnx");
            let partial_path = self.models_dir.join(format!("{}.partial", model.id));

            model.installed = model_path.exists();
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
        let partial_path = self.models_dir.join(format!("{}.partial", model_info.id));

        if model_path.exists() {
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

        fs::rename(&partial_path, &model_path)?;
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

        if !settings.tts_enabled {
            debug!("TTS speak skipped: tts_enabled is false");
            return Ok(());
        }

        let model_id = match settings.selected_tts_model {
            Some(model_id) => model_id,
            None => {
                let message = "preflight: no TTS model selected";
                self.emit_tts_error(message);
                return Err(anyhow::anyhow!(message));
            }
        };

        let model_path = self.model_file_path(&model_id);
        if !model_path.exists() {
            let message = format!(
                "preflight: selected TTS model file not found at {}",
                model_path.display()
            );
            self.emit_tts_error(&message);
            return Err(anyhow::anyhow!(message));
        }

        let temp_wav_path = std::env::temp_dir().join(format!(
            "handy-tts-{}.wav",
            chrono::Utc::now().timestamp_millis()
        ));

        let _ = self.app_handle.emit(
            "tts-speaking-started",
            serde_json::json!({"playbackAttemptId": format!("tts-{}", chrono::Utc::now().timestamp_millis())}),
        );

        if let Err(err) = self.run_piper_to_wav(text, &model_path, &temp_wav_path) {
            self.emit_tts_error(&err.to_string());
            let _ = fs::remove_file(&temp_wav_path);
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
                return Err(anyhow::anyhow!(message));
            }
        }

        if let Err(err) = self.play_audio_file(&temp_wav_path, settings.selected_output_device.clone(), 1.0)
        {
            let message = format!("playback: {}", err);
            self.emit_tts_error(&message);
            let _ = fs::remove_file(&temp_wav_path);
            return Err(anyhow::anyhow!(message));
        }

        let _ = fs::remove_file(&temp_wav_path);

        let _ = self.app_handle.emit("tts-speaking-finished", serde_json::json!({}));

        Ok(())
    }

    fn run_piper_to_wav(&self, text: &str, model_path: &PathBuf, wav_path: &PathBuf) -> Result<()> {
        Self::run_piper_cli_to_wav(text, model_path, wav_path)
    }

    pub(crate) fn run_piper_cli_to_wav(
        text: &str,
        model_path: &PathBuf,
        wav_path: &PathBuf,
    ) -> Result<()> {
        let candidates = Self::piper_command_candidates();
        let mut spawn_errors: Vec<String> = Vec::new();

        for candidate in &candidates {
            let mut command = Command::new(candidate);
            command
                .arg("--model")
                .arg(model_path)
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
