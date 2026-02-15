use crate::llm_inference::acquire_llm_inference_permit;
use crate::managers::llm_models::LlmModelManager;
use crate::local_llm::LocalLlmHelloSettings;
use log::{info, warn};
use once_cell::sync::Lazy;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use tauri::{AppHandle, Manager};
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration, Instant};

const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:4891";
const DEFAULT_READY_TIMEOUT_SECS: u64 = 120;
const HANDY_LLAMA_COMPLETION_TIMEOUT_SECS: u64 = 300;
const LLAMA_SERVER_SHUTDOWN_WAIT_SECS: u64 = 2;
const SERVER_STATUS_NONE: u8 = 0;
const SERVER_STATUS_ACTIVE: u8 = 1;
const SERVER_STATUS_IDLE: u8 = 2;

static LLAMA_SERVER_STATUS: AtomicU8 = AtomicU8::new(SERVER_STATUS_NONE);
static LLAMA_SERVER_PROCESS: Lazy<Mutex<Option<Child>>> = Lazy::new(|| Mutex::new(None));

#[derive(Debug, Clone)]
pub struct LlamaServerCompletion {
    pub text: String,
    pub tokens_generated: u32,
    pub elapsed_ms: u64,
}

#[derive(Serialize)]
struct LlamaChatCompletionRequest {
    model: String,
    messages: Vec<LlamaChatMessage>,
    max_tokens: u32,
    temperature: f32,
    top_p: f32,
    stream: bool,
}

#[derive(Serialize, Deserialize)]
struct LlamaChatMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct LlamaChatCompletionResponse {
    choices: Vec<LlamaChatCompletionChoice>,
    usage: Option<LlamaChatCompletionUsage>,
}

#[derive(Deserialize)]
struct LlamaChatCompletionChoice {
    message: LlamaChatMessage,
}

#[derive(Deserialize)]
struct LlamaChatCompletionUsage {
    completion_tokens: Option<u32>,
}

pub async fn run_llama_server_completion(
    app: &AppHandle,
    model_path: &Path,
    prompt: &str,
    settings: &LocalLlmHelloSettings,
) -> Result<LlamaServerCompletion, String> {
    set_server_status_active();
    let _permit = acquire_llm_inference_permit().await;
    let server_url =
        std::env::var("HANDY_LLM_SERVER_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
    let http_client = Client::new();

    ensure_server_running(app, &http_client, &server_url, model_path).await?;

    let start = Instant::now();
    let request_body = LlamaChatCompletionRequest {
        model: "local".to_string(),
        messages: vec![
            LlamaChatMessage {
                role: "system".to_string(),
                content: "You are a helpful assistant.".to_string(),
            },
            LlamaChatMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ],
        max_tokens: settings.max_tokens,
        temperature: settings.temperature,
        top_p: settings.top_p,
        stream: false,
    };

    let payload = serde_json::to_string_pretty(&request_body)
        .unwrap_or_else(|_| "<failed to serialize request body>".to_string());
    info!("Local LLM chat completion request body: {}", payload);

    set_server_status_active();

    let response = http_client
        .post(format!("{}/v1/chat/completions", server_url))
        .json(&request_body)
        .timeout(Duration::from_secs(resolve_llama_completion_timeout_secs()))
        .send()
        .await
        .map_err(|err| {
            set_server_status_none();
            if err.is_timeout() {
                return format!(
                    "Local llama-server completion timed out after {}s",
                    resolve_llama_completion_timeout_secs()
                );
            }
            format!("Failed to call llama-server: {err}")
        })?;

    let elapsed_ms = start.elapsed().as_millis() as u64;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        set_server_status_idle();
        return Err(format!("llama-server returned {status}: {body}"));
    }

    let completion: LlamaChatCompletionResponse = response
        .json()
        .await
        .map_err(|err| {
            set_server_status_idle();
            format!("Failed to parse llama-server response: {err}")
        })?;

    let text = completion
        .choices
        .first()
        .map(|choice| choice.message.content.trim().to_string())
        .unwrap_or_default();
    let tokens_generated = completion
        .usage
        .and_then(|usage| usage.completion_tokens)
        .unwrap_or(0);

    set_server_status_idle();

    Ok(LlamaServerCompletion {
        text,
        tokens_generated,
        elapsed_ms,
    })
}

pub async fn get_llama_server_status() -> String {
    match LLAMA_SERVER_STATUS.load(Ordering::Relaxed) {
        SERVER_STATUS_ACTIVE => "active".to_string(),
        SERVER_STATUS_IDLE => "idle".to_string(),
        _ => {
            let server_url = std::env::var("HANDY_LLM_SERVER_URL")
                .unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
            let http_client = Client::new();
            if check_server_ready(&http_client, &server_url).await {
                LLAMA_SERVER_STATUS.store(SERVER_STATUS_IDLE, Ordering::Relaxed);
                "idle".to_string()
            } else {
                LLAMA_SERVER_STATUS.store(SERVER_STATUS_NONE, Ordering::Relaxed);
                "none".to_string()
            }
        }
    }
}

pub async fn prewarm_llama_server(app: &AppHandle) -> Result<(), String> {
    if std::env::var("HANDY_LLM_STUB").ok().as_deref() == Some("1") {
        return Ok(());
    }

    set_server_status_active();
    let model_manager = app.state::<Arc<LlmModelManager>>();
    let selected_model_path = model_manager
        .get_selected_model_id()
        .and_then(|selected_id| model_manager.get_model_path(&selected_id).ok());

    let model_path = if let Some(path) = selected_model_path {
        path
    } else {
        let fallback_downloaded = model_manager
            .get_available_models()
            .into_iter()
            .find(|model| model.is_downloaded)
            .and_then(|model| model_manager.get_model_path(&model.id).ok());

        match fallback_downloaded {
            Some(path) => path,
            None => {
                set_server_status_none();
                return Err(
                    "No downloaded local LLM model available for prewarm; skipping startup prewarm"
                        .to_string(),
                );
            }
        }
    };

    let server_url =
        std::env::var("HANDY_LLM_SERVER_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
    let http_client = Client::new();
    ensure_server_running(app, &http_client, &server_url, model_path.as_path()).await?;
    set_server_status_idle();
    Ok(())
}

pub async fn shutdown_llama_server_on_exit() -> Result<(), String> {
    let mut guard = LLAMA_SERVER_PROCESS.lock().await;
    let mut child = match guard.take() {
        Some(child) => child,
        None => {
            set_server_status_none();
            info!("llama-server shutdown skipped: no tracked process");
            return Ok(());
        }
    };
    drop(guard);

    match child.try_wait() {
        Ok(Some(status)) => {
            set_server_status_none();
            info!("llama-server already exited before shutdown hook: {status}");
            return Ok(());
        }
        Ok(None) => {}
        Err(err) => {
            set_server_status_none();
            warn!("Failed to query llama-server process state during shutdown: {err}");
        }
    }

    if let Err(err) = child.kill().await {
        warn!("Failed to send llama-server kill signal: {err}");
    }

    match tokio::time::timeout(
        Duration::from_secs(LLAMA_SERVER_SHUTDOWN_WAIT_SECS),
        child.wait(),
    )
    .await
    {
        Ok(Ok(status)) => {
            info!("llama-server shutdown complete with status {status}");
        }
        Ok(Err(err)) => {
            warn!("Failed waiting for llama-server exit: {err}");
        }
        Err(_) => {
            warn!(
                "Timed out waiting {}s for llama-server process to exit",
                LLAMA_SERVER_SHUTDOWN_WAIT_SECS
            );
        }
    }

    set_server_status_none();
    Ok(())
}

async fn ensure_server_running(
    app: &AppHandle,
    http_client: &Client,
    server_url: &str,
    model_path: &Path,
) -> Result<(), String> {
    set_server_status_active();

    if std::env::var("HANDY_LLM_SERVER_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .is_some()
    {
        if check_server_ready(http_client, server_url).await {
            set_server_status_idle();
            return Ok(());
        }
        set_server_status_none();
        return Err("HANDY_LLM_SERVER_URL is set but server is not reachable".to_string());
    }

    if check_server_ready(http_client, server_url).await {
        set_server_status_idle();
        return Ok(());
    }

    {
        let mut guard = LLAMA_SERVER_PROCESS.lock().await;
        if let Some(child) = guard.as_mut() {
            if let Ok(Some(_)) = child.try_wait() {
                *guard = None;
            }
        }

        if guard.is_none() {
            let server_binary = resolve_llama_server_binary(app)?;
            validate_llama_server_runtime(&server_binary)?;
            let mut command = Command::new(server_binary);
            apply_llama_server_spawn_config(&mut command, model_path, server_url);

            let child = command
                .spawn()
                .map_err(|err| format!("Failed to spawn llama-server: {err}"))?;

            *guard = Some(child);
        }
    }

    let wait_secs: u64 = std::env::var("HANDY_LLAMA_SERVER_READY_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_READY_TIMEOUT_SECS);
    let max_checks = (wait_secs * 1000) / 250;

    for _ in 0..max_checks {
        if check_server_ready(http_client, server_url).await {
            set_server_status_idle();
            return Ok(());
        }

        let mut guard = LLAMA_SERVER_PROCESS.lock().await;
        if let Some(child) = guard.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                let stderr = read_child_stderr(child).await;
                *guard = None;
                set_server_status_none();
                if let Some(stderr) = stderr {
                    let details = stderr.trim();
                    if !details.is_empty() {
                        return Err(format!(
                            "llama-server exited early: {status}. stderr: {details}"
                        ));
                    }
                }
                return Err(format!("llama-server exited early: {status}"));
            }
        } else {
            set_server_status_none();
            return Err("llama-server process disappeared during startup".to_string());
        }
        drop(guard);

        sleep(Duration::from_millis(250)).await;
    }

    let mut guard = LLAMA_SERVER_PROCESS.lock().await;
    let stderr = if let Some(child) = guard.as_mut() {
        let stderr = read_child_stderr(child).await;
        let _ = child.kill().await;
        stderr
    } else {
        None
    };
    *guard = None;
    set_server_status_none();
    if let Some(stderr) = stderr {
        Err(format!(
            "llama-server did not become ready. stderr: {}",
            stderr.trim()
        ))
    } else {
        Err("llama-server did not become ready".to_string())
    }
}

fn validate_llama_server_runtime(server_binary: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if cfg!(debug_assertions) {
            return Ok(());
        }

        let required = ["llama.dll", "ggml.dll", "ggml-base.dll", "ggml-cpu.dll"];

        let mut missing = Vec::new();
        for dll in required {
            let dll_exists = server_binary
                .parent()
                .map(|parent| parent.join(dll).exists())
                .unwrap_or(false);

            if !dll_exists {
                missing.push(dll);
            }
        }

        if !missing.is_empty() {
            let server_dir = server_binary
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "<unknown>".to_string());
            return Err(format!(
                "llama-server runtime dependency missing: {}. Ensure these DLLs are bundled next to llama-server.exe in {}.",
                missing.join(", "),
                server_dir
            ));
        }
    }

    Ok(())
}

async fn check_server_ready(http_client: &Client, base_url: &str) -> bool {
    let health = http_client
        .get(format!("{}/health", base_url))
        .timeout(Duration::from_millis(750))
        .send()
        .await
        .map(|resp| resp.status().is_success())
        .unwrap_or(false);

    if health {
        return true;
    }

    http_client
        .get(format!("{}/v1/models", base_url))
        .timeout(Duration::from_millis(750))
        .send()
        .await
        .map(|resp| resp.status().is_success())
        .unwrap_or(false)
}

fn resolve_llama_server_binary(app: &AppHandle) -> Result<PathBuf, String> {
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
                return Err(
                    "HANDY_LLAMA_CPP_PATH points to a directory without llama-server".to_string(),
                );
            }
            return Ok(candidate);
        }
    }

    let binary_name = if cfg!(target_os = "windows") {
        "llama-server.exe"
    } else {
        "llama-server"
    };

    let resource_path = app
        .path()
        .resolve(
            format!("resources/llama/{}", binary_name),
            tauri::path::BaseDirectory::Resource,
        )
        .map_err(|e| format!("Failed to resolve llama.cpp binary: {e}"))?;

    if resource_path.exists() {
        Ok(resource_path)
    } else {
        Err("Local llama.cpp binary not found".to_string())
    }
}

fn server_port(server_url: &str) -> String {
    server_url.rsplit(':').next().unwrap_or("4891").to_string()
}

fn resolve_llama_completion_timeout_secs() -> u64 {
    std::env::var("HANDY_LLAMA_COMPLETION_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(HANDY_LLAMA_COMPLETION_TIMEOUT_SECS)
}

fn apply_llama_server_spawn_config(command: &mut Command, model_path: &Path, server_url: &str) {
    let ctx_size = std::env::var("HANDY_LLAMA_SERVER_CTX_SIZE")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "2048".to_string());

    let threads = std::env::var("HANDY_LLAMA_SERVER_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|v| *v > 0)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|v| v.get())
                .unwrap_or(4)
                .min(4)
        });

    command
        .arg("-m")
        .arg(model_path)
        .arg("-c")
        .arg(ctx_size)
        .arg("--threads")
        .arg(threads.to_string())
        .arg("--threads-batch")
        .arg(threads.to_string())
        .arg("--threads-http")
        .arg("2")
        .arg("--parallel")
        .arg("1")
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(server_port(server_url))
        .arg("--log-disable")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        command.creation_flags(0x08000000);
    }
}

async fn read_child_stderr(child: &mut Child) -> Option<String> {
    let mut stderr = child.stderr.take()?;
    let mut buffer = Vec::new();
    if stderr.read_to_end(&mut buffer).await.is_ok() {
        return Some(String::from_utf8_lossy(&buffer).to_string());
    }
    None
}

fn set_server_status_none() {
    LLAMA_SERVER_STATUS.store(SERVER_STATUS_NONE, Ordering::Relaxed);
}

fn set_server_status_active() {
    LLAMA_SERVER_STATUS.store(SERVER_STATUS_ACTIVE, Ordering::Relaxed);
}

fn set_server_status_idle() {
    LLAMA_SERVER_STATUS.store(SERVER_STATUS_IDLE, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Client;
    use serde_json::Value;

    const SMOKE_TEST_URL: &str = "http://127.0.0.1:4892";

    #[test]
    fn llama_server_inference_smoke_test() {
        if std::env::var("RUN_LLAMA_SMOKE_TEST").ok().as_deref() != Some("1") {
            eprintln!(
                "Skipping llama smoke test: set RUN_LLAMA_SMOKE_TEST=1 to enable"
            );
            return;
        }

        let server_path = match std::env::var("HANDY_LLAMA_SERVER_PATH") {
            Ok(value) if !value.trim().is_empty() => PathBuf::from(value),
            _ => {
                eprintln!(
                    "Skipping llama smoke test: HANDY_LLAMA_SERVER_PATH is not set"
                );
                return;
            }
        };

        let model_path = match std::env::var("HANDY_LLAMA_MODEL_PATH") {
            Ok(value) if !value.trim().is_empty() => PathBuf::from(value),
            _ => {
                eprintln!(
                    "Skipping llama smoke test: HANDY_LLAMA_MODEL_PATH is not set"
                );
                return;
            }
        };

        if !server_path.exists() {
            eprintln!(
                "Skipping llama smoke test: server binary not found at {}",
                server_path.display()
            );
            return;
        }
        if !model_path.exists() {
            eprintln!(
                "Skipping llama smoke test: model file not found at {}",
                model_path.display()
            );
            return;
        }

        let runtime = tokio::runtime::Runtime::new().expect("create tokio runtime");
        runtime.block_on(async {
            let _ = shutdown_llama_server_on_exit().await;

            let client = Client::new();
            let mut command = Command::new(&server_path);
            apply_llama_server_spawn_config(&mut command, model_path.as_path(), SMOKE_TEST_URL);

            let child = command.spawn().expect("spawn llama-server smoke process");
            {
                let mut guard = LLAMA_SERVER_PROCESS.lock().await;
                *guard = Some(child);
            }

            let wait_started = Instant::now();
            while wait_started.elapsed() < Duration::from_secs(60) {
                if check_server_ready(&client, SMOKE_TEST_URL).await {
                    break;
                }
                sleep(Duration::from_millis(250)).await;
            }

            assert!(
                check_server_ready(&client, SMOKE_TEST_URL).await,
                "llama-server did not become ready at {}",
                SMOKE_TEST_URL
            );

            let request_body = serde_json::json!({
                "model": "local",
                "messages": [
                    {
                        "role": "system",
                        "content": "Return strict JSON only, no markdown or prose."
                    },
                    {
                        "role": "user",
                        "content": "Return exactly this JSON object: {\"questions\":[{\"field\":\"location\",\"question\":\"Where did the incident occur?\"}]}"
                    }
                ],
                "max_tokens": 96,
                "temperature": 0.0,
                "top_p": 1.0,
                "stream": false
            });

            let response = client
                .post(format!("{}/v1/chat/completions", SMOKE_TEST_URL))
                .json(&request_body)
                .timeout(Duration::from_secs(resolve_llama_completion_timeout_secs()))
                .send()
                .await
                .expect("send smoke completion request");

            assert!(response.status().is_success(), "smoke completion HTTP failure");

            let payload: Value = response.json().await.expect("parse smoke completion response");
            let raw_content = payload
                .get("choices")
                .and_then(|choices| choices.as_array())
                .and_then(|choices| choices.first())
                .and_then(|choice| choice.get("message"))
                .and_then(|message| message.get("content"))
                .and_then(|content| content.as_str())
                .expect("completion content string");

            let parsed: Value = serde_json::from_str(raw_content)
                .expect("completion content should be strict JSON");

            let questions = parsed
                .get("questions")
                .and_then(|value| value.as_array())
                .expect("questions must be an array");

            for item in questions {
                assert!(
                    item.get("field").and_then(|value| value.as_str()).is_some(),
                    "each question item must have string field"
                );
                assert!(
                    item.get("question").and_then(|value| value.as_str()).is_some(),
                    "each question item must have string question"
                );
            }

            shutdown_llama_server_on_exit()
                .await
                .expect("shutdown llama-server after smoke test");

            assert!(
                !check_server_ready(&client, SMOKE_TEST_URL).await,
                "llama-server should be unreachable after shutdown"
            );

            let guard = LLAMA_SERVER_PROCESS.lock().await;
            assert!(guard.is_none(), "llama-server process should not be tracked");
        });
    }
}
