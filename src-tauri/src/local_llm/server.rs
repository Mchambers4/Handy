use crate::llm_inference::acquire_llm_inference_permit;
use crate::local_llm::LocalLlmHelloSettings;
use log::info;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::time::{sleep, Duration, Instant};

const DEFAULT_SERVER_URL: &str = "http://127.0.0.1:4891";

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
    let _permit = acquire_llm_inference_permit().await;
    let server_url =
        std::env::var("HANDY_LLM_SERVER_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
    let http_client = Client::new();

    let mut server_process =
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

    let response = http_client
        .post(format!("{}/v1/chat/completions", server_url))
        .json(&request_body)
        .send()
        .await
        .map_err(|err| format!("Failed to call llama-server: {err}"))?;

    let elapsed_ms = start.elapsed().as_millis() as u64;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        let _ = stop_server(&mut server_process).await;
        return Err(format!("llama-server returned {status}: {body}"));
    }

    let completion: LlamaChatCompletionResponse = response
        .json()
        .await
        .map_err(|err| format!("Failed to parse llama-server response: {err}"))?;

    let text = completion
        .choices
        .first()
        .map(|choice| choice.message.content.trim().to_string())
        .unwrap_or_default();
    let tokens_generated = completion
        .usage
        .and_then(|usage| usage.completion_tokens)
        .unwrap_or(0);

    let _ = stop_server(&mut server_process).await;

    Ok(LlamaServerCompletion {
        text,
        tokens_generated,
        elapsed_ms,
    })
}

async fn ensure_server_running(
    app: &AppHandle,
    http_client: &Client,
    server_url: &str,
    model_path: &Path,
) -> Result<Option<Child>, String> {
    if std::env::var("HANDY_LLM_SERVER_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .is_some()
    {
        if check_server_ready(http_client, server_url).await {
            return Ok(None);
        }
        return Err("HANDY_LLM_SERVER_URL is set but server is not reachable".to_string());
    }

    if check_server_ready(http_client, server_url).await {
        return Ok(None);
    }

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

    let mut child = command
        .spawn()
        .map_err(|err| format!("Failed to spawn llama-server: {err}"))?;

    let wait_secs: u64 = std::env::var("HANDY_LLAMA_SERVER_READY_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(180);
    let max_checks = (wait_secs * 1000) / 250;

    for _ in 0..max_checks {
        if check_server_ready(http_client, server_url).await {
            return Ok(Some(child));
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("llama-server exited early: {status}"));
        }
        sleep(Duration::from_millis(250)).await;
    }

    let stderr = read_child_stderr(&mut child).await;
    let _ = child.kill().await;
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
    let response = http_client
        .get(format!("{}/v1/models", base_url))
        .timeout(Duration::from_millis(500))
        .send()
        .await;
    response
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

async fn stop_server(server_process: &mut Option<Child>) -> Result<(), String> {
    if let Some(child) = server_process.as_mut() {
        let _ = child.kill().await;
    }
    Ok(())
}

async fn read_child_stderr(child: &mut Child) -> Option<String> {
    let mut stderr = child.stderr.take()?;
    let mut buffer = Vec::new();
    if stderr.read_to_end(&mut buffer).await.is_ok() {
        return Some(String::from_utf8_lossy(&buffer).to_string());
    }
    None
}
