use crate::local_llm::{run_llama_server_completion, LocalLlmHelloSettings};
use crate::settings::get_settings;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

const DEFAULT_PROMPT: &str = "Say hello from llama-server in one sentence.";

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LocalLlmHelloResponse {
    pub text: String,
    pub tokens_generated: u32,
    pub elapsed_ms: u64,
}

#[tauri::command]
#[specta::specta]
pub async fn run_local_llm_hello(
    app: AppHandle,
    prompt: Option<String>,
) -> Result<LocalLlmHelloResponse, String> {
    let settings = get_settings(&app);
    let model_path = validate_model_path(&settings.local_llm_hello_model_path)?;
    let prompt = prompt.unwrap_or_else(|| DEFAULT_PROMPT.to_string());
    let hello_settings = LocalLlmHelloSettings {
        model_path: settings.local_llm_hello_model_path.clone(),
        max_tokens: settings.local_llm_hello_max_tokens,
        temperature: settings.local_llm_hello_temperature,
        top_p: settings.local_llm_hello_top_p,
        stop_on_newline: false,
        grammar: None,
        grammar_root: None,
    };
    let completion = run_llama_server_completion(
        &app,
        Path::new(&model_path),
        &prompt,
        &hello_settings,
    )
    .await
    .map_err(|err| format!("Local LLM task failed: {err}"))?;

    Ok(LocalLlmHelloResponse {
        text: completion.text,
        tokens_generated: completion.tokens_generated,
        elapsed_ms: completion.elapsed_ms,
    })
}

fn validate_model_path(model_path: &Option<String>) -> Result<PathBuf, String> {
    let model_path = model_path.as_ref().ok_or_else(|| {
        "Local LLM model path is not set".to_string()
    })?;

    let trimmed = model_path.trim();
    if trimmed.is_empty() {
        return Err("Local LLM model path is empty".to_string());
    }

    let path = PathBuf::from(trimmed);
    if !path.exists() {
        return Err(format!("Local LLM model path not found: {}", trimmed));
    }

    Ok(path)
}

