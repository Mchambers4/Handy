use crate::managers::llm_models::LlmModelManager;
use crate::settings::LocalTypeaheadPerformanceMode;
use crate::llm_inference::acquire_llm_inference_permit;
use log::{debug, info};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tokio::process::Command;
use tokio::sync::{watch, Mutex, Semaphore};
use tokio::time::sleep;

const DEFAULT_TIMEOUT_MS: u64 = 5000;
const DEFAULT_TEMPERATURE: f32 = 0.2;
const DEFAULT_TOP_P: f32 = 0.95;
const DEFAULT_REPEAT_PENALTY: f32 = 1.1;
const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:4891";
const FAST_CTX_SIZE: &str = "1024";
const QUALITY_CTX_SIZE: &str = "2048";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LlmSuggestStatus {
    Ok,
    Empty,
    Timeout,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LlmSuggestRequest {
    pub note_id: String,
    pub cursor_pos: usize,
    pub full_text: String,
    pub prefix: String,
    pub context_text: String,
    pub max_tokens: usize,
    pub request_id: String,
    pub performance_mode: Option<LocalTypeaheadPerformanceMode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LlmSuggestResponse {
    pub request_id: String,
    pub suggestion_text: String,
    pub latency_ms: u64,
    pub status: LlmSuggestStatus,
}

#[derive(Serialize)]
struct LlamaCompletionRequest {
    model: String,
    prompt: String,
    max_tokens: u32,
    temperature: f32,
    top_p: f32,
    repeat_penalty: f32,
    stream: bool,
}

#[derive(Deserialize)]
struct LlamaCompletionResponse {
    choices: Vec<LlamaCompletionChoice>,
}

#[derive(Deserialize)]
struct LlamaCompletionChoice {
    text: String,
}

pub struct LlmManager {
    app_handle: AppHandle,
    cancel_tx: watch::Sender<String>,
    generation_semaphore: Semaphore,
    server_process: Mutex<Option<tokio::process::Child>>,
    http_client: Client,
    server_url: String,
}

impl LlmManager {
    pub fn new(app_handle: &AppHandle) -> Self {
        let (cancel_tx, _cancel_rx) = watch::channel(String::new());
        let server_url = std::env::var("HANDY_LLM_SERVER_URL")
            .unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
        Self {
            app_handle: app_handle.clone(),
            cancel_tx,
            generation_semaphore: Semaphore::new(1),
            server_process: Mutex::new(None),
            http_client: Client::new(),
            server_url,
        }
    }

    pub async fn suggest(&self, request: LlmSuggestRequest) -> Result<LlmSuggestResponse, String> {
        let _permit = self
            .generation_semaphore
            .acquire()
            .await
            .map_err(|_| "Failed to acquire generation lock".to_string())?;
        let _global_permit = acquire_llm_inference_permit().await;

        let request_id = request.request_id.clone();
        let _ = self.cancel_tx.send(request_id.clone());

        if std::env::var("HANDY_LLM_STUB").ok().as_deref() == Some("1") {
            return Ok(LlmSuggestResponse {
                request_id,
                suggestion_text: "stub".to_string(),
                latency_ms: 1,
                status: LlmSuggestStatus::Ok,
            });
        }

        let model_path = self.resolve_model_path().await?;
        let prompt = request.context_text.clone();
        let prefix = request.prefix.clone();
        if prompt.trim().is_empty() {
            return Ok(LlmSuggestResponse {
                request_id,
                suggestion_text: String::new(),
                latency_ms: 0,
                status: LlmSuggestStatus::Empty,
            });
        }

        let server_url = self.ensure_server_running(&model_path).await?;
        debug!("Using llama-server at {}", server_url);

        let start = Instant::now();
        let request_body = LlamaCompletionRequest {
            model: "local".to_string(),
            prompt,
            max_tokens: request.max_tokens as u32,
            temperature: DEFAULT_TEMPERATURE,
            top_p: DEFAULT_TOP_P,
            repeat_penalty: DEFAULT_REPEAT_PENALTY,
            stream: false,
        };

        let response = self
            .http_client
            .post(format!("{}/v1/completions", server_url))
            .json(&request_body)
            .timeout(Duration::from_millis(DEFAULT_TIMEOUT_MS))
            .send()
            .await
            .map_err(|e| format!("Failed to call llama-server: {}", e))?;

        let latency_ms = start.elapsed().as_millis() as u64;
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("llama-server returned {}: {}", status, body));
        }

        let completion: LlamaCompletionResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse llama-server response: {}", e))?;

        let mut suggestion = completion
            .choices
            .first()
            .map(|choice| choice.text.to_string())
            .unwrap_or_default();

            let full_text_key = request.full_text.trim();
            let prefix_key = prefix.trim();
        debug!("Typeahead prefix: {:?}", prefix_key);
        let mut trimmed = suggestion.trim_start().to_string();
            if !full_text_key.is_empty() && trimmed.to_lowercase().starts_with(&full_text_key.to_lowercase()) {
                trimmed = trimmed[full_text_key.len()..].trim_start().to_string();
            } else if !prefix_key.is_empty() && trimmed.to_lowercase().starts_with(&prefix_key.to_lowercase()) {
                trimmed = trimmed[prefix_key.len()..].trim_start().to_string();
            }
        trimmed = trimmed.trim().to_string();
        suggestion = if trimmed.is_empty() { trimmed } else { format!(" {}", trimmed) };

        let status = if suggestion.is_empty() {
            LlmSuggestStatus::Empty
        } else {
            LlmSuggestStatus::Ok
        };

        Ok(LlmSuggestResponse {
            request_id,
            suggestion_text: suggestion,
            latency_ms,
            status,
        })
    }

    async fn resolve_model_path(&self) -> Result<PathBuf, String> {
        let model_manager = self.app_handle.state::<Arc<LlmModelManager>>();

        if let Some(selected_id) = model_manager.get_selected_model_id() {
            if let Ok(path) = model_manager.get_model_path(&selected_id) {
                return Ok(path);
            }
        }

        let available_models = model_manager.get_available_models();
        if let Some(downloaded) = available_models.iter().find(|model| model.is_downloaded) {
            model_manager
                .set_selected_model_id(&downloaded.id)
                .map_err(|e| e.to_string())?;
            let _ = self
                .app_handle
                .emit("llm-model-selection-changed", downloaded.id.clone());
            return model_manager
                .get_model_path(&downloaded.id)
                .map_err(|e| e.to_string());
        }

        let default_id = model_manager.default_model_id().to_string();
        info!(
            "No LLM models available. Auto-downloading default model: {}",
            default_id
        );
        model_manager
            .download_model(&default_id)
            .await
            .map_err(|e| e.to_string())?;
        model_manager
            .set_selected_model_id(&default_id)
            .map_err(|e| e.to_string())?;
        let _ = self
            .app_handle
            .emit("llm-model-selection-changed", default_id.clone());
        model_manager
            .get_model_path(&default_id)
            .map_err(|e| e.to_string())
    }

    fn resolve_llama_server_binary(&self) -> Result<PathBuf, String> {
        if let Ok(path) = std::env::var("HANDY_LLAMA_CPP_PATH") {
            let candidate = PathBuf::from(path);
            if candidate.exists() {
                if candidate.is_dir() {
                    let dir_server = candidate.join(if cfg!(target_os = "windows") {
                        "llama-server.exe"
                    } else {
                        "llama-server"
                    });
                    if dir_server.exists() {
                        return Ok(dir_server);
                    }
                    return Err("HANDY_LLAMA_CPP_PATH points to a directory without llama-server".to_string());
                }

                if let Some(file_name) = candidate.file_name().and_then(|name| name.to_str()) {
                    if file_name.eq_ignore_ascii_case("llama-cli.exe")
                        || file_name.eq_ignore_ascii_case("llama-completion.exe")
                        || file_name == "llama-cli"
                        || file_name == "llama-completion"
                    {
                        return Err("For llama-server mode, point HANDY_LLAMA_CPP_PATH to llama-server (or its folder).".to_string());
                    }
                }

                return Ok(candidate);
            }
        }

        let binary_name = if cfg!(target_os = "windows") {
            "llama-server.exe"
        } else {
            "llama-server"
        };

        let resource_path = self
            .app_handle
            .path()
            .resolve(
                format!("resources/llama/{}", binary_name),
                tauri::path::BaseDirectory::Resource,
            )
            .map_err(|e| format!("Failed to resolve llama.cpp binary: {}", e))?;

        if resource_path.exists() {
            Ok(resource_path)
        } else {
            Err("Local llama.cpp binary not found".to_string())
        }
    }

    fn context_size_for_mode(&self, mode: LocalTypeaheadPerformanceMode) -> &'static str {
        match mode {
            LocalTypeaheadPerformanceMode::Fast => FAST_CTX_SIZE,
            LocalTypeaheadPerformanceMode::Quality => QUALITY_CTX_SIZE,
        }
    }

    async fn ensure_server_running(&self, model_path: &PathBuf) -> Result<String, String> {
        if std::env::var("HANDY_LLM_SERVER_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .is_some()
        {
            if self.check_server_ready(&self.server_url).await {
                return Ok(self.server_url.clone());
            }
            return Err("HANDY_LLM_SERVER_URL is set but server is not reachable".to_string());
        }

        if self.check_server_ready(&self.server_url).await {
            return Ok(self.server_url.clone());
        }

        let mut guard = self.server_process.lock().await;
        if guard.as_ref().is_none() {
            let server_binary = self.resolve_llama_server_binary()?;
            let mut command = Command::new(server_binary);
            command
                .arg("-m")
                .arg(model_path)
                .arg("--host")
                .arg("127.0.0.1")
                .arg("--port")
                .arg(self.server_port())
                .arg("--log-disable")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null());

            let child = command
                .spawn()
                .map_err(|e| format!("Failed to spawn llama-server: {}", e))?;
            *guard = Some(child);
        }
        drop(guard);

        for _ in 0..20 {
            if self.check_server_ready(&self.server_url).await {
                return Ok(self.server_url.clone());
            }
            sleep(Duration::from_millis(250)).await;
        }

        Err("llama-server did not become ready".to_string())
    }

    async fn check_server_ready(&self, base_url: &str) -> bool {
        let response = self
            .http_client
            .get(format!("{}/v1/models", base_url))
            .timeout(Duration::from_millis(500))
            .send()
            .await;
        response.map(|resp| resp.status().is_success()).unwrap_or(false)
    }

    fn server_port(&self) -> String {
        self.server_url
            .rsplit(':')
            .next()
            .unwrap_or("4891")
            .to_string()
    }

    pub async fn check_ready(&self) -> Result<bool, String> {
        let model_path = self.resolve_model_path().await;
        if model_path.is_err() {
            return Ok(false);
        }

        if std::env::var("HANDY_LLM_SERVER_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .is_some()
        {
            return Ok(self.check_server_ready(&self.server_url).await);
        }

        let server_binary = self.resolve_llama_server_binary();
        if server_binary.is_err() {
            return Ok(false);
        }

        Ok(true)
    }
}