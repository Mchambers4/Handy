#[cfg(feature = "internal-llm")]
use crate::local_llm::get_llama_server_status;
#[cfg(feature = "internal-llm")]
use crate::local_llm::{run_llama_server_completion, LocalLlmHelloSettings};
#[cfg(feature = "internal-llm")]
use crate::managers::llm_models::LlmModelManager;
#[cfg(feature = "internal-llm")]
use crate::settings::get_settings;
#[cfg(feature = "internal-llm")]
use crate::settings::INTERNAL_POST_PROCESS_PROVIDER_ID;
use serde::{Deserialize, Serialize};
use specta::Type;
#[cfg(feature = "internal-llm")]
use std::sync::Arc;
use tauri::AppHandle;
#[cfg(feature = "internal-llm")]
use tauri::Manager;

#[cfg(feature = "internal-llm")]
const DEFAULT_PROMPT: &str = "Say hello from llama-server in one sentence.";

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct LocalLlmHelloResponse {
    pub text: String,
    pub tokens_generated: u32,
    pub elapsed_ms: u64,
}

#[cfg(feature = "internal-llm")]
#[tauri::command]
#[specta::specta]
pub async fn run_local_llm_hello(
    app: AppHandle,
    prompt: Option<String>,
) -> Result<LocalLlmHelloResponse, String> {
    let settings = get_settings(&app);
    if settings.post_process_provider_id != INTERNAL_POST_PROCESS_PROVIDER_ID {
        return Err(
            "Local llama-server is disabled while AI Processing Location is set to Agency"
                .to_string(),
        );
    }

    let model_manager = app.state::<Arc<LlmModelManager>>();
    let model_path = model_manager
        .resolve_active_model_path()
        .await
        .map_err(|e| e.to_string())?;
    let prompt = prompt.unwrap_or_else(|| DEFAULT_PROMPT.to_string());
    let hello_settings = LocalLlmHelloSettings {
        model_path: Some(model_path.to_string_lossy().to_string()),
        max_tokens: settings.local_llm_hello_max_tokens,
        temperature: settings.local_llm_hello_temperature,
        top_p: settings.local_llm_hello_top_p,
        stop_on_newline: false,
        grammar: None,
        grammar_root: None,
    };
    let completion =
        run_llama_server_completion(&app, model_path.as_path(), &prompt, &hello_settings)
            .await
            .map_err(|err| format!("Local LLM task failed: {err}"))?;

    Ok(LocalLlmHelloResponse {
        text: completion.text,
        tokens_generated: completion.tokens_generated,
        elapsed_ms: completion.elapsed_ms,
    })
}

#[cfg(feature = "internal-llm")]
#[tauri::command]
#[specta::specta]
pub async fn get_llama_server_status_command() -> Result<String, String> {
    Ok(get_llama_server_status().await)
}

#[cfg(not(feature = "internal-llm"))]
#[tauri::command]
#[specta::specta]
pub async fn run_local_llm_hello(
    _app: AppHandle,
    _prompt: Option<String>,
) -> Result<LocalLlmHelloResponse, String> {
    Err("Internal LLM is disabled in this build".to_string())
}

#[cfg(not(feature = "internal-llm"))]
#[tauri::command]
#[specta::specta]
pub async fn get_llama_server_status_command() -> Result<String, String> {
    Ok("none".to_string())
}
