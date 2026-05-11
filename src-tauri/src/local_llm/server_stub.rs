use crate::local_llm::LocalLlmHelloSettings;
use std::path::Path;
use tauri::AppHandle;

#[derive(Debug, Clone)]
pub struct LlamaServerCompletion {
    pub text: String,
    pub tokens_generated: u32,
    pub elapsed_ms: u64,
}

pub async fn run_llama_server_completion(
    _app: &AppHandle,
    _model_path: &Path,
    _prompt: &str,
    _settings: &LocalLlmHelloSettings,
) -> Result<LlamaServerCompletion, String> {
    Err("Internal LLM is disabled in this build".to_string())
}

#[allow(dead_code)]
pub async fn get_llama_server_status() -> String {
    "none".to_string()
}

pub async fn prewarm_llama_server(_app: &AppHandle) -> Result<(), String> {
    Ok(())
}

pub async fn shutdown_llama_server_on_exit() -> Result<(), String> {
    Ok(())
}
