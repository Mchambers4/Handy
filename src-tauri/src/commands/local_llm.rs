use crate::local_llm::{LocalLlmHelloSettings, LocalLlmRunner};
use crate::settings::get_settings;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;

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
    let hello_settings = LocalLlmHelloSettings {
        model_path: settings.local_llm_hello_model_path.clone(),
        max_tokens: settings.local_llm_hello_max_tokens,
        temperature: settings.local_llm_hello_temperature,
        top_p: settings.local_llm_hello_top_p,
        stop_on_newline: false,
        grammar: None,
        grammar_root: None,
    };

    let result = tauri::async_runtime::spawn_blocking(move || {
        let runner = LocalLlmRunner::new();
        runner.run_hello(prompt, &hello_settings)
    })
    .await
    .map_err(|err| format!("Local LLM task failed: {err}"))?
    .map_err(|err| err.message)?;

    Ok(LocalLlmHelloResponse {
        text: result.text,
        tokens_generated: result.tokens_generated,
        elapsed_ms: result.elapsed_ms as u64,
    })
}
