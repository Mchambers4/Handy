use std::path::Path;

#[derive(Debug, Clone)]
pub struct LocalLlmHelloSettings {
    pub model_path: Option<String>,
    pub max_tokens: u32,
    pub temperature: f32,
    pub top_p: f32,
    pub stop_on_newline: bool,
    pub grammar: Option<String>,
    pub grammar_root: Option<String>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct LocalLlmHelloResult {
    pub text: String,
    pub tokens_generated: u32,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone)]
pub struct LocalLlmError {
    pub message: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct LocalLlmRunner;

#[allow(dead_code)]
impl LocalLlmRunner {
    pub fn new() -> Self {
        Self
    }

    pub fn run_hello(
        &self,
        _prompt: Option<String>,
        _settings: &LocalLlmHelloSettings,
    ) -> Result<LocalLlmHelloResult, LocalLlmError> {
        Err(LocalLlmError {
            message: "Internal LLM is disabled in this build".to_string(),
        })
    }
}

#[allow(dead_code)]
pub(crate) fn validate_model_path(_model_path: &Option<String>) -> Result<String, LocalLlmError> {
    Err(LocalLlmError {
        message: "Internal LLM is disabled in this build".to_string(),
    })
}

#[allow(dead_code)]
pub(crate) fn resolve_model_path(path: &Path) -> Result<String, LocalLlmError> {
    let display = path.display().to_string();
    Err(LocalLlmError {
        message: format!(
            "Internal LLM is disabled in this build (cannot resolve path: {})",
            display
        ),
    })
}
