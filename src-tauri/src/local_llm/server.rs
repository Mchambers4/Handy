use crate::llm_inference::acquire_llm_inference_permit;
use crate::managers::llm_models::LlmModelManager;
use crate::local_llm::LocalLlmHelloSettings;
use log::info;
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
        .send()
        .await
        .map_err(|err| {
            set_server_status_none();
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
    let model_path = model_manager
        .resolve_active_model_path()
        .await
        .map_err(|e| {
            set_server_status_none();
            e.to_string()
        })?;

    let server_url =
        std::env::var("HANDY_LLM_SERVER_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
    let http_client = Client::new();
    ensure_server_running(app, &http_client, &server_url, model_path.as_path()).await?;
    set_server_status_idle();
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
            let mut command = Command::new(server_binary);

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
