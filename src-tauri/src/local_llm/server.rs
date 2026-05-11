use crate::llm_inference::acquire_llm_inference_permit;
use crate::local_llm::prepare_llama_server_binary_for_spawn;
use crate::local_llm::LocalLlmHelloSettings;
use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryError, TelemetryEventInput, TelemetryOutcome,
    TelemetryStage,
};
use crate::managers::llm_models::LlmModelManager;
use log::{info, warn};
use once_cell::sync::Lazy;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio::fs::OpenOptions;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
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
const LLAMA_TELEMETRY_TAG: &str = "feature.llm";
const LLAMA_TELEMETRY_SOURCE: &str = "local_llm.server";
const LLAMA_STDERR_TAIL_LINE_LIMIT: usize = 80;
const LLAMA_STDERR_LINE_CHAR_LIMIT: usize = 512;
const LLAMA_STDERR_LOG_FILE: &str = "llama-server-stderr.log";

static LLAMA_SERVER_STATUS: AtomicU8 = AtomicU8::new(SERVER_STATUS_NONE);
static LLAMA_SERVER_PROCESS: Lazy<Mutex<Option<Child>>> = Lazy::new(|| Mutex::new(None));
static LLAMA_SERVER_STDERR_TAIL: Lazy<Mutex<VecDeque<String>>> =
    Lazy::new(|| Mutex::new(VecDeque::new()));
static LLAMA_CHAT_REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);
static LLAMA_CHAT_IN_FLIGHT: AtomicU32 = AtomicU32::new(0);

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
    let request_id = next_llama_chat_request_id();
    let completion_timeout_secs = resolve_llama_completion_timeout_secs();
    emit_llama_telemetry(
        app,
        DebugLogSeverity::Info,
        "llama.chat.completion",
        TelemetryOutcome::Started,
        "Starting local llama-server chat completion",
        None,
        Some(llama_context_with_request(
            [
                ("component", "local_llm".to_string()),
                ("action", "chat_completion".to_string()),
                ("provider", "llama-server".to_string()),
                ("model", "local".to_string()),
                ("status", "started".to_string()),
            ],
            Some(request_id.as_str()),
            None,
            None,
        )),
        None,
    );

    set_server_status_active();
    let queue_wait_start = Instant::now();
    let _permit = acquire_llm_inference_permit().await;
    let queue_wait_ms = queue_wait_start.elapsed().as_millis() as u64;
    let in_flight_count = LLAMA_CHAT_IN_FLIGHT.fetch_add(1, Ordering::SeqCst) + 1;
    let _in_flight_guard = LlamaChatInFlightGuard;

    emit_llama_telemetry(
        app,
        DebugLogSeverity::Info,
        "llama.chat.completion",
        TelemetryOutcome::Progress,
        format!(
            "Acquired local llama inference slot (queue_wait_ms={queue_wait_ms}, in_flight_count={in_flight_count})"
        ),
        Some(queue_wait_ms),
        Some(llama_context_with_request(
            [
                ("action", "chat_completion".to_string()),
                ("provider", "llama-server".to_string()),
                ("status", "acquired".to_string()),
            ],
            Some(request_id.as_str()),
            Some(queue_wait_ms),
            Some(in_flight_count),
        )),
        None,
    );

    let server_url =
        std::env::var("HANDY_LLM_SERVER_URL").unwrap_or_else(|_| DEFAULT_SERVER_URL.to_string());
    let http_client = Client::new();

    ensure_server_running(
        app,
        &http_client,
        &server_url,
        model_path,
        Some(request_id.as_str()),
        Some(queue_wait_ms),
        Some(in_flight_count),
    )
    .await?;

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

    emit_llama_telemetry(
        app,
        DebugLogSeverity::Info,
        "llama.chat.completion",
        TelemetryOutcome::Progress,
        "llama-server ready; sending chat completion request",
        None,
        Some(llama_context_with_request(
            [
                ("action", "chat_completion".to_string()),
                ("provider", "llama-server".to_string()),
                ("status", "requesting".to_string()),
            ],
            Some(request_id.as_str()),
            Some(queue_wait_ms),
            Some(in_flight_count),
        )),
        None,
    );

    set_server_status_active();

    let response = match http_client
        .post(format!("{}/v1/chat/completions", server_url))
        .json(&request_body)
        .timeout(Duration::from_secs(completion_timeout_secs))
        .send()
        .await
    {
        Ok(response) => response,
        Err(err) => {
            set_server_status_none();
            if err.is_timeout() {
                let timeout_diagnostics =
                    gather_llama_timeout_diagnostics(&http_client, &server_url).await;
                let message = format!(
                    "Local llama-server completion timed out after {}s ({})",
                    completion_timeout_secs, timeout_diagnostics
                );
                emit_llama_telemetry(
                    app,
                    DebugLogSeverity::Error,
                    "llama.chat.completion",
                    TelemetryOutcome::Timeout,
                    message.clone(),
                    Some(start.elapsed().as_millis() as u64),
                    Some(llama_context_with_request(
                        [
                            ("action", "chat_completion".to_string()),
                            ("provider", "llama-server".to_string()),
                            ("reason", "timeout".to_string()),
                            ("status", "error".to_string()),
                        ],
                        Some(request_id.as_str()),
                        Some(queue_wait_ms),
                        Some(in_flight_count),
                    )),
                    Some(TelemetryError {
                        kind: "timeout".to_string(),
                        message_sanitized: Some(format!(
                            "llama completion request timed out ({})",
                            timeout_diagnostics
                        )),
                        code: Some("completion_timeout".to_string()),
                        retryable: Some(true),
                    }),
                );
                warn!("{}", message);
                return Err(message);
            }
            let message = format!("Failed to call llama-server: {err}");
            emit_llama_telemetry(
                app,
                DebugLogSeverity::Error,
                "llama.chat.completion",
                TelemetryOutcome::Error,
                message.clone(),
                Some(start.elapsed().as_millis() as u64),
                Some(llama_context_with_request(
                    [
                        ("action", "chat_completion".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("reason", "request_failed".to_string()),
                        ("status", "error".to_string()),
                    ],
                    Some(request_id.as_str()),
                    Some(queue_wait_ms),
                    Some(in_flight_count),
                )),
                Some(TelemetryError {
                    kind: "network".to_string(),
                    message_sanitized: Some("Failed to call llama-server".to_string()),
                    code: Some("request_failed".to_string()),
                    retryable: Some(true),
                }),
            );
            return Err(message);
        }
    };

    let elapsed_ms = start.elapsed().as_millis() as u64;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        set_server_status_idle();
        let message = format!("llama-server returned {status}: {body}");
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Warn,
            "llama.chat.completion",
            TelemetryOutcome::Error,
            message.clone(),
            Some(elapsed_ms),
            Some(llama_context_with_request(
                [
                    ("action", "chat_completion".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("status", "http_error".to_string()),
                ],
                Some(request_id.as_str()),
                Some(queue_wait_ms),
                Some(in_flight_count),
            )),
            Some(TelemetryError {
                kind: "upstream".to_string(),
                message_sanitized: Some("llama-server returned non-success status".to_string()),
                code: Some(status.as_u16().to_string()),
                retryable: Some(true),
            }),
        );
        return Err(message);
    }

    let completion: LlamaChatCompletionResponse = response.json().await.map_err(|err| {
        set_server_status_idle();
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Error,
            "llama.chat.completion",
            TelemetryOutcome::Error,
            "Failed to parse llama-server response",
            Some(elapsed_ms),
            Some(llama_context_with_request(
                [
                    ("action", "chat_completion".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("reason", "parse_error".to_string()),
                    ("status", "error".to_string()),
                ],
                Some(request_id.as_str()),
                Some(queue_wait_ms),
                Some(in_flight_count),
            )),
            Some(TelemetryError {
                kind: "upstream".to_string(),
                message_sanitized: Some("Failed to parse llama-server response".to_string()),
                code: Some("parse_error".to_string()),
                retryable: Some(false),
            }),
        );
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

    emit_llama_telemetry(
        app,
        DebugLogSeverity::Info,
        "llama.chat.completion",
        TelemetryOutcome::Success,
        format!("Local llama-server chat completion succeeded (tokens={tokens_generated})"),
        Some(elapsed_ms),
        Some(llama_context_with_request(
            [
                ("action", "chat_completion".to_string()),
                ("provider", "llama-server".to_string()),
                ("status", "success".to_string()),
            ],
            Some(request_id.as_str()),
            Some(queue_wait_ms),
            Some(in_flight_count),
        )),
        None,
    );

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
    ensure_server_running(
        app,
        &http_client,
        &server_url,
        model_path.as_path(),
        None,
        None,
        None,
    )
    .await?;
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
    request_id: Option<&str>,
    queue_wait_ms: Option<u64>,
    in_flight_count: Option<u32>,
) -> Result<(), String> {
    set_server_status_active();
    emit_llama_telemetry(
        app,
        DebugLogSeverity::Info,
        "llama.server.ensure_running",
        TelemetryOutcome::Started,
        "Ensuring local llama-server process is running",
        None,
        Some(llama_context_with_request(
            [
                ("component", "local_llm".to_string()),
                ("action", "ensure_running".to_string()),
                ("provider", "llama-server".to_string()),
                ("status", "started".to_string()),
            ],
            request_id,
            queue_wait_ms,
            in_flight_count,
        )),
        None,
    );

    let readiness_start = Instant::now();

    if std::env::var("HANDY_LLM_SERVER_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .is_some()
    {
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Info,
            "llama.server.health_check",
            TelemetryOutcome::Started,
            "Using external llama-server URL and running health checks",
            None,
            Some(llama_context_with_request(
                [
                    ("action", "health_check".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("status", "started".to_string()),
                ],
                request_id,
                queue_wait_ms,
                in_flight_count,
            )),
            None,
        );
        if check_server_ready(http_client, server_url).await {
            set_server_status_idle();
            emit_llama_telemetry(
                app,
                DebugLogSeverity::Info,
                "llama.server.health_check",
                TelemetryOutcome::Success,
                "External llama-server is reachable",
                Some(readiness_start.elapsed().as_millis() as u64),
                Some(llama_context_with_request(
                    [
                        ("action", "health_check".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("status", "success".to_string()),
                    ],
                    request_id,
                    queue_wait_ms,
                    in_flight_count,
                )),
                None,
            );
            return Ok(());
        }
        set_server_status_none();
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Error,
            "llama.server.health_check",
            TelemetryOutcome::Error,
            "HANDY_LLM_SERVER_URL is set but llama-server is not reachable",
            Some(readiness_start.elapsed().as_millis() as u64),
            Some(llama_context_with_request(
                [
                    ("action", "health_check".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("status", "error".to_string()),
                    ("reason", "external_unreachable".to_string()),
                ],
                request_id,
                queue_wait_ms,
                in_flight_count,
            )),
            Some(TelemetryError {
                kind: "network".to_string(),
                message_sanitized: Some("External llama-server is not reachable".to_string()),
                code: Some("external_server_unreachable".to_string()),
                retryable: Some(false),
            }),
        );
        return Err("HANDY_LLM_SERVER_URL is set but server is not reachable".to_string());
    }

    if check_server_ready(http_client, server_url).await {
        set_server_status_idle();
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Info,
            "llama.server.health_check",
            TelemetryOutcome::Success,
            "Existing llama-server instance is already ready",
            Some(readiness_start.elapsed().as_millis() as u64),
            Some(llama_context_with_request(
                [
                    ("action", "health_check".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("status", "already_ready".to_string()),
                ],
                request_id,
                queue_wait_ms,
                in_flight_count,
            )),
            None,
        );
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
            let runtime_binary = prepare_llama_server_binary_for_spawn(app, &server_binary)?;
            clear_llama_stderr_tail().await;
            emit_llama_telemetry(
                app,
                DebugLogSeverity::Info,
                "llama.server.spawn",
                TelemetryOutcome::Started,
                "Spawning local llama-server process",
                None,
                Some(llama_context_with_request(
                    [
                        ("action", "spawn".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("status", "started".to_string()),
                    ],
                    request_id,
                    queue_wait_ms,
                    in_flight_count,
                )),
                None,
            );
            let mut command = Command::new(&runtime_binary);
            if let Some(runtime_dir) = runtime_binary.parent() {
                command.current_dir(runtime_dir);
            }
            apply_llama_server_spawn_config(&mut command, model_path, server_url);

            let child = command
                .spawn()
                .map_err(|err| format!("Failed to spawn llama-server: {err}"))?;
            let mut child = child;
            attach_llama_stderr_capture(app, &mut child);

            emit_llama_telemetry(
                app,
                DebugLogSeverity::Info,
                "llama.server.spawn",
                TelemetryOutcome::Success,
                format!(
                    "Spawned local llama-server process{}",
                    child
                        .id()
                        .map(|pid| format!(" (pid={pid})"))
                        .unwrap_or_default()
                ),
                Some(readiness_start.elapsed().as_millis() as u64),
                Some(llama_context_with_request(
                    [
                        ("action", "spawn".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("status", "success".to_string()),
                    ],
                    request_id,
                    queue_wait_ms,
                    in_flight_count,
                )),
                None,
            );

            *guard = Some(child);
        }
    }

    let wait_secs: u64 = std::env::var("HANDY_LLAMA_SERVER_READY_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_READY_TIMEOUT_SECS);
    let max_checks = (wait_secs * 1000) / 250;

    for attempt in 1..=max_checks {
        if check_server_ready(http_client, server_url).await {
            set_server_status_idle();
            emit_llama_telemetry(
                app,
                DebugLogSeverity::Info,
                "llama.server.health_check",
                TelemetryOutcome::Success,
                format!("llama-server passed health checks on attempt {attempt}"),
                Some(readiness_start.elapsed().as_millis() as u64),
                Some(llama_context_with_request(
                    [
                        ("action", "health_check".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("status", "success".to_string()),
                        ("attempt", attempt.to_string()),
                    ],
                    request_id,
                    queue_wait_ms,
                    in_flight_count,
                )),
                None,
            );
            return Ok(());
        }

        if attempt == 1 || attempt % 10 == 0 || attempt == max_checks {
            emit_llama_telemetry(
                app,
                DebugLogSeverity::Debug,
                "llama.server.health_check",
                TelemetryOutcome::Progress,
                format!("llama-server health check attempt {attempt} is not ready yet"),
                Some(readiness_start.elapsed().as_millis() as u64),
                Some(llama_context_with_request(
                    [
                        ("action", "health_check".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("status", "retrying".to_string()),
                        ("attempt", attempt.to_string()),
                        ("retry", "true".to_string()),
                    ],
                    request_id,
                    queue_wait_ms,
                    in_flight_count,
                )),
                None,
            );
        }

        let mut guard = LLAMA_SERVER_PROCESS.lock().await;
        if let Some(child) = guard.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                let stderr = match read_child_stderr(child).await {
                    Some(stderr) => Some(stderr),
                    None => current_llama_stderr_tail_nonempty().await,
                };
                *guard = None;
                set_server_status_none();
                if let Some(stderr) = stderr {
                    let details = stderr.trim();
                    if !details.is_empty() {
                        emit_llama_telemetry(
                            app,
                            DebugLogSeverity::Error,
                            "llama.server.spawn",
                            TelemetryOutcome::Error,
                            format!("llama-server exited early: {status}"),
                            Some(readiness_start.elapsed().as_millis() as u64),
                            Some(llama_context_with_request(
                                [
                                    ("action", "spawn".to_string()),
                                    ("provider", "llama-server".to_string()),
                                    ("status", "error".to_string()),
                                    ("reason", "early_exit".to_string()),
                                    ("attempt", attempt.to_string()),
                                ],
                                request_id,
                                queue_wait_ms,
                                in_flight_count,
                            )),
                            Some(TelemetryError {
                                kind: "system".to_string(),
                                message_sanitized: Some(
                                    "llama-server exited during startup".to_string(),
                                ),
                                code: Some("early_exit".to_string()),
                                retryable: Some(false),
                            }),
                        );
                        return Err(format!(
                            "llama-server exited early: {status}. stderr: {details}"
                        ));
                    }
                }
                emit_llama_telemetry(
                    app,
                    DebugLogSeverity::Error,
                    "llama.server.spawn",
                    TelemetryOutcome::Error,
                    format!("llama-server exited early: {status}"),
                    Some(readiness_start.elapsed().as_millis() as u64),
                    Some(llama_context_with_request(
                        [
                            ("action", "spawn".to_string()),
                            ("provider", "llama-server".to_string()),
                            ("status", "error".to_string()),
                            ("reason", "early_exit".to_string()),
                            ("attempt", attempt.to_string()),
                        ],
                        request_id,
                        queue_wait_ms,
                        in_flight_count,
                    )),
                    Some(TelemetryError {
                        kind: "system".to_string(),
                        message_sanitized: Some("llama-server exited during startup".to_string()),
                        code: Some("early_exit".to_string()),
                        retryable: Some(false),
                    }),
                );
                return Err(format!("llama-server exited early: {status}"));
            }
        } else {
            set_server_status_none();
            emit_llama_telemetry(
                app,
                DebugLogSeverity::Error,
                "llama.server.spawn",
                TelemetryOutcome::Error,
                "llama-server process disappeared during startup",
                Some(readiness_start.elapsed().as_millis() as u64),
                Some(llama_context_with_request(
                    [
                        ("action", "spawn".to_string()),
                        ("provider", "llama-server".to_string()),
                        ("status", "error".to_string()),
                        ("reason", "process_missing".to_string()),
                        ("attempt", attempt.to_string()),
                    ],
                    request_id,
                    queue_wait_ms,
                    in_flight_count,
                )),
                Some(TelemetryError {
                    kind: "system".to_string(),
                    message_sanitized: Some(
                        "llama-server process disappeared during startup".to_string(),
                    ),
                    code: Some("process_disappeared".to_string()),
                    retryable: Some(false),
                }),
            );
            return Err("llama-server process disappeared during startup".to_string());
        }
        drop(guard);

        sleep(Duration::from_millis(250)).await;
    }

    let mut guard = LLAMA_SERVER_PROCESS.lock().await;
    let stderr = if let Some(child) = guard.as_mut() {
        let stderr = match read_child_stderr(child).await {
            Some(stderr) => Some(stderr),
            None => current_llama_stderr_tail_nonempty().await,
        };
        let _ = child.kill().await;
        stderr
    } else {
        current_llama_stderr_tail_nonempty().await
    };
    *guard = None;
    set_server_status_none();
    if let Some(stderr) = stderr {
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Error,
            "llama.server.health_check",
            TelemetryOutcome::Timeout,
            "llama-server did not become ready before timeout",
            Some(readiness_start.elapsed().as_millis() as u64),
            Some(llama_context_with_request(
                [
                    ("action", "health_check".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("status", "timeout".to_string()),
                    ("reason", "startup_timeout".to_string()),
                ],
                request_id,
                queue_wait_ms,
                in_flight_count,
            )),
            Some(TelemetryError {
                kind: "timeout".to_string(),
                message_sanitized: Some("llama-server startup health checks timed out".to_string()),
                code: Some("startup_timeout".to_string()),
                retryable: Some(false),
            }),
        );
        Err(format!(
            "llama-server did not become ready. stderr: {}",
            stderr.trim()
        ))
    } else {
        emit_llama_telemetry(
            app,
            DebugLogSeverity::Error,
            "llama.server.health_check",
            TelemetryOutcome::Timeout,
            "llama-server did not become ready before timeout",
            Some(readiness_start.elapsed().as_millis() as u64),
            Some(llama_context_with_request(
                [
                    ("action", "health_check".to_string()),
                    ("provider", "llama-server".to_string()),
                    ("status", "timeout".to_string()),
                    ("reason", "startup_timeout".to_string()),
                ],
                request_id,
                queue_wait_ms,
                in_flight_count,
            )),
            Some(TelemetryError {
                kind: "timeout".to_string(),
                message_sanitized: Some("llama-server startup health checks timed out".to_string()),
                code: Some("startup_timeout".to_string()),
                retryable: Some(false),
            }),
        );
        Err("llama-server did not become ready".to_string())
    }
}

fn emit_llama_telemetry(
    app: &AppHandle,
    level: DebugLogSeverity,
    event: &str,
    outcome: TelemetryOutcome,
    message: impl Into<String>,
    duration_ms: Option<u64>,
    safe_context: Option<HashMap<String, String>>,
    error: Option<TelemetryError>,
) {
    let Some(debug_logs_manager) = app.try_state::<Arc<DebugLogsManager>>() else {
        return;
    };

    let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
        level,
        event: event.to_string(),
        stage: TelemetryStage::Llm,
        outcome,
        tag: LLAMA_TELEMETRY_TAG.to_string(),
        message: message.into(),
        source: Some(LLAMA_TELEMETRY_SOURCE.to_string()),
        context: None,
        session_id: None,
        entity_ids: None,
        duration_ms,
        error,
        safe_context,
    });
}

fn llama_context<const N: usize>(pairs: [(&str, String); N]) -> HashMap<String, String> {
    pairs
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect()
}

fn llama_context_with_request<const N: usize>(
    pairs: [(&str, String); N],
    request_id: Option<&str>,
    queue_wait_ms: Option<u64>,
    in_flight_count: Option<u32>,
) -> HashMap<String, String> {
    let mut context = llama_context(pairs);
    if let Some(request_id) = request_id {
        context.insert("request_id".to_string(), request_id.to_string());
    }
    if let Some(queue_wait_ms) = queue_wait_ms {
        context.insert("queue_wait_ms".to_string(), queue_wait_ms.to_string());
    }
    if let Some(in_flight_count) = in_flight_count {
        context.insert("in_flight_count".to_string(), in_flight_count.to_string());
    }
    context
}

fn next_llama_chat_request_id() -> String {
    format!(
        "llama-chat-{}",
        LLAMA_CHAT_REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

struct LlamaChatInFlightGuard;

impl Drop for LlamaChatInFlightGuard {
    fn drop(&mut self) {
        LLAMA_CHAT_IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
    }
}

async fn gather_llama_timeout_diagnostics(http_client: &Client, server_url: &str) -> String {
    let health = probe_llama_endpoint(http_client, &format!("{}/health", server_url)).await;
    let models = probe_llama_endpoint(http_client, &format!("{}/v1/models", server_url)).await;

    let process = {
        let mut guard = LLAMA_SERVER_PROCESS.lock().await;
        match guard.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(Some(status)) => {
                    let stderr_tail = match read_child_stderr(child).await {
                        Some(stderr) => Some(stderr),
                        None => current_llama_stderr_tail_nonempty().await,
                    }
                    .map(|value| {
                        value
                            .chars()
                            .rev()
                            .take(180)
                            .collect::<String>()
                            .chars()
                            .rev()
                            .collect::<String>()
                    })
                    .unwrap_or_default();
                    *guard = None;
                    if stderr_tail.is_empty() {
                        format!("exited:{status}")
                    } else {
                        format!("exited:{status}:stderr_tail={stderr_tail}")
                    }
                }
                Ok(None) => "running".to_string(),
                Err(error) => format!("state_error:{error}"),
            },
            None => "not_tracked".to_string(),
        }
    };

    format!("health={health};models={models};process={process}")
}

async fn probe_llama_endpoint(http_client: &Client, url: &str) -> String {
    match http_client
        .get(url)
        .timeout(Duration::from_secs(2))
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                "ok".to_string()
            } else {
                format!("http_{}", response.status().as_u16())
            }
        }
        Err(error) if error.is_timeout() => "timeout".to_string(),
        Err(error) => format!("error:{}", error),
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

fn attach_llama_stderr_capture(app: &AppHandle, child: &mut Child) {
    let Some(stderr) = child.stderr.take() else {
        return;
    };

    let app_handle = app.clone();
    let log_path = app
        .path()
        .app_log_dir()
        .ok()
        .map(|dir| dir.join(LLAMA_STDERR_LOG_FILE));

    tauri::async_runtime::spawn(async move {
        let mut reader = BufReader::new(stderr);
        let mut line = String::new();

        loop {
            line.clear();
            let bytes_read = match reader.read_line(&mut line).await {
                Ok(value) => value,
                Err(error) => {
                    warn!("Failed reading llama-server stderr stream: {error}");
                    break;
                }
            };

            if bytes_read == 0 {
                break;
            }

            let text = line.trim_end_matches(['\r', '\n']);
            if text.is_empty() {
                continue;
            }

            let capped = cap_line_chars(text, LLAMA_STDERR_LINE_CHAR_LIMIT);
            warn!("llama-server stderr: {}", capped);
            push_llama_stderr_tail(capped.clone()).await;

            if let Some(path) = log_path.as_ref() {
                let _ = append_llama_stderr_log_line(path, &capped).await;
            }

            let _ = emit_llama_stderr_telemetry(&app_handle, &capped);
        }
    });
}

async fn append_llama_stderr_log_line(path: &Path, line: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| format!("Failed creating llama stderr log dir: {error}"))?;
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .await
        .map_err(|error| format!("Failed opening llama stderr log file: {error}"))?;

    file.write_all(line.as_bytes())
        .await
        .map_err(|error| format!("Failed writing llama stderr log line: {error}"))?;
    file.write_all(b"\n")
        .await
        .map_err(|error| format!("Failed writing llama stderr newline: {error}"))?;

    Ok(())
}

fn emit_llama_stderr_telemetry(app: &AppHandle, line: &str) -> Result<(), String> {
    let Some(debug_logs_manager) = app.try_state::<Arc<DebugLogsManager>>() else {
        return Ok(());
    };

    let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
        level: DebugLogSeverity::Debug,
        event: "llama.server.stderr".to_string(),
        stage: TelemetryStage::Llm,
        outcome: TelemetryOutcome::Progress,
        tag: LLAMA_TELEMETRY_TAG.to_string(),
        message: format!("llama-server stderr: {line}"),
        source: Some(LLAMA_TELEMETRY_SOURCE.to_string()),
        context: None,
        session_id: None,
        entity_ids: None,
        duration_ms: None,
        error: None,
        safe_context: Some(llama_context([
            ("action", "stderr".to_string()),
            ("provider", "llama-server".to_string()),
            ("status", "progress".to_string()),
        ])),
    });

    Ok(())
}

async fn push_llama_stderr_tail(line: String) {
    let mut guard = LLAMA_SERVER_STDERR_TAIL.lock().await;
    guard.push_back(line);
    while guard.len() > LLAMA_STDERR_TAIL_LINE_LIMIT {
        guard.pop_front();
    }
}

async fn clear_llama_stderr_tail() {
    let mut guard = LLAMA_SERVER_STDERR_TAIL.lock().await;
    guard.clear();
}

async fn current_llama_stderr_tail_nonempty() -> Option<String> {
    let guard = LLAMA_SERVER_STDERR_TAIL.lock().await;
    if guard.is_empty() {
        None
    } else {
        Some(guard.iter().cloned().collect::<Vec<_>>().join("\n"))
    }
}

fn cap_line_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }

    value.chars().take(max_chars).collect::<String>()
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
            eprintln!("Skipping llama smoke test: set RUN_LLAMA_SMOKE_TEST=1 to enable");
            return;
        }

        let server_path = match std::env::var("HANDY_LLAMA_SERVER_PATH") {
            Ok(value) if !value.trim().is_empty() => PathBuf::from(value),
            _ => {
                eprintln!("Skipping llama smoke test: HANDY_LLAMA_SERVER_PATH is not set");
                return;
            }
        };

        let model_path = match std::env::var("HANDY_LLAMA_MODEL_PATH") {
            Ok(value) if !value.trim().is_empty() => PathBuf::from(value),
            _ => {
                eprintln!("Skipping llama smoke test: HANDY_LLAMA_MODEL_PATH is not set");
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
