use crate::local_llm::{
    run_llama_server_completion, LocalLlmError, LocalLlmHelloSettings, LocalLlmRunner,
};
use crate::managers::llm_models::LlmModelManager;
use crate::managers::qa::QaEntry;
use log::{info, warn};
use serde::Deserialize;
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

const ALLOWED_FIELDS: [&str; 6] = [
    "location", "datetime", "reason", "people", "actions", "outcome",
];

#[derive(Debug, Clone)]
pub struct QuestionPromptOutput {
    pub question: Option<String>,
    pub is_done: bool,
}

#[derive(Debug, Clone)]
pub struct FinalPromptOutput {
    pub narrative: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "action")]
enum QaAction {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "ask")]
    Ask { field: String, question: String },
}

#[allow(dead_code)]
pub fn run_question_prompt(
    runner: &LocalLlmRunner,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    qa_entries: &[QaEntry],
    step_index: i64,
) -> Result<QuestionPromptOutput, LocalLlmError> {
    if step_index >= 2 {
        return Ok(QuestionPromptOutput {
            question: None,
            is_done: true,
        });
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        &qa_block,
        Some(step_index),
    );

    let mut question_settings = settings.clone();
    question_settings.temperature = 0.0;
    question_settings.top_p = 1.0;
    question_settings.max_tokens = 96;
    question_settings.stop_on_newline = false;
    question_settings.grammar = None;
    question_settings.grammar_root = None;

    let result = runner.run_hello(Some(prompt), &question_settings);

    match &result {
        Ok(output) => {
            info!(
                "Local LLM QA: thread_id={} prompt_kind=question step_index={} model_path={} tokens_generated={} elapsed_ms={} status=success",
                thread_id,
                step_index,
                settings
                    .model_path
                    .as_deref()
                    .unwrap_or("(unset)"),
                output.tokens_generated,
                output.elapsed_ms
            );
        }
        Err(err) => {
            warn!(
                "Local LLM QA: thread_id={} prompt_kind=question step_index={} model_path={} status=failure error={}",
                thread_id,
                step_index,
                settings
                    .model_path
                    .as_deref()
                    .unwrap_or("(unset)"),
                err.message
            );
        }
    }

    let result = result?;
    parse_question_output(&result.text)
}

pub async fn run_question_prompt_server(
    app: &AppHandle,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    qa_entries: &[QaEntry],
    step_index: i64,
) -> Result<QuestionPromptOutput, LocalLlmError> {
    if step_index >= 2 {
        return Ok(QuestionPromptOutput {
            question: None,
            is_done: true,
        });
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        &qa_block,
        Some(step_index),
    );

    let mut question_settings = settings.clone();
    question_settings.temperature = 0.0;
    question_settings.top_p = 1.0;
    question_settings.max_tokens = 96;
    question_settings.stop_on_newline = false;
    question_settings.grammar = None;
    question_settings.grammar_root = None;

    let model_path = resolve_model_path(app, settings).await?;
    let result =
        run_llama_server_completion(app, Path::new(&model_path), &prompt, &question_settings)
            .await
            .map_err(|err| LocalLlmError { message: err })?;

    info!(
        "Local LLM QA: thread_id={} prompt_kind=question step_index={} model_path={} tokens_generated={} elapsed_ms={} status=success",
        thread_id,
        step_index,
        model_path,
        result.tokens_generated,
        result.elapsed_ms
    );

    parse_question_output(&result.text)
}

#[allow(dead_code)]
pub fn run_final_prompt(
    runner: &LocalLlmRunner,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    qa_entries: &[QaEntry],
) -> Result<FinalPromptOutput, LocalLlmError> {
    let mut final_settings = settings.clone();
    if final_settings.max_tokens < 256 {
        final_settings.max_tokens = 256;
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(prompt_template, transcript, &qa_block, None);

    let result = runner.run_hello(Some(prompt.clone()), &final_settings);

    match &result {
        Ok(output) => {
            info!(
                "Local LLM QA: thread_id={} prompt_kind=final model_path={} tokens_generated={} elapsed_ms={} status=success",
                thread_id,
                settings
                    .model_path
                    .as_deref()
                    .unwrap_or("(unset)"),
                output.tokens_generated,
                output.elapsed_ms
            );
        }
        Err(err) => {
            warn!(
                "Local LLM QA: thread_id={} prompt_kind=final model_path={} status=failure error={}",
                thread_id,
                settings
                    .model_path
                    .as_deref()
                    .unwrap_or("(unset)"),
                err.message
            );
        }
    }

    let result = result?;
    let mut narrative = result.text.trim().to_string();
    if narrative.is_empty() {
        warn!(
            "Local LLM QA: empty final narrative; retrying with higher token budget thread_id={} max_tokens={} temperature={} top_p={}",
            thread_id,
            final_settings.max_tokens,
            final_settings.temperature,
            final_settings.top_p
        );

        let mut retry_settings = final_settings.clone();
        if retry_settings.max_tokens < 512 {
            retry_settings.max_tokens = 512;
        }
        if retry_settings.temperature < 0.7 {
            retry_settings.temperature = 0.7;
        }
        if retry_settings.top_p < 0.95 {
            retry_settings.top_p = 0.95;
        }

        let retry_prompt = format!("{prompt}\n\nStart immediately with the narrative paragraph.");
        let retry_result = runner.run_hello(Some(retry_prompt), &retry_settings)?;
        narrative = retry_result.text.trim().to_string();
        if narrative.is_empty() {
            return Err(LocalLlmError {
                message: "Local LLM returned an empty draft narrative".to_string(),
            });
        }
    }

    Ok(FinalPromptOutput { narrative })
}

pub async fn run_final_prompt_server(
    app: &AppHandle,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    qa_entries: &[QaEntry],
) -> Result<FinalPromptOutput, LocalLlmError> {
    let mut final_settings = settings.clone();
    if final_settings.max_tokens < 256 {
        final_settings.max_tokens = 256;
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(prompt_template, transcript, &qa_block, None);

    let model_path = resolve_model_path(app, settings).await?;
    let result = run_llama_server_completion(app, Path::new(&model_path), &prompt, &final_settings)
        .await
        .map_err(|err| LocalLlmError { message: err })?;

    info!(
        "Local LLM QA: thread_id={} prompt_kind=final model_path={} tokens_generated={} elapsed_ms={} status=success",
        thread_id,
        model_path,
        result.tokens_generated,
        result.elapsed_ms
    );

    let mut narrative = result.text.trim().to_string();
    if narrative.is_empty() {
        warn!(
            "Local LLM QA: empty final narrative; retrying with higher token budget thread_id={} max_tokens={} temperature={} top_p={}",
            thread_id,
            final_settings.max_tokens,
            final_settings.temperature,
            final_settings.top_p
        );

        let mut retry_settings = final_settings.clone();
        if retry_settings.max_tokens < 512 {
            retry_settings.max_tokens = 512;
        }
        if retry_settings.temperature < 0.7 {
            retry_settings.temperature = 0.7;
        }
        if retry_settings.top_p < 0.95 {
            retry_settings.top_p = 0.95;
        }

        let retry_prompt = format!("{prompt}\n\nStart immediately with the narrative paragraph.");
        let retry_result = run_llama_server_completion(
            app,
            Path::new(&model_path),
            &retry_prompt,
            &retry_settings,
        )
        .await
        .map_err(|err| LocalLlmError { message: err })?;
        narrative = retry_result.text.trim().to_string();
        if narrative.is_empty() {
            return Err(LocalLlmError {
                message: "Local LLM returned an empty draft narrative".to_string(),
            });
        }
    }

    Ok(FinalPromptOutput { narrative })
}

pub async fn run_cleanup_prompt_server(
    app: &AppHandle,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
) -> Result<String, LocalLlmError> {
    let mut cleanup_settings = settings.clone();
    if cleanup_settings.max_tokens < 256 {
        cleanup_settings.max_tokens = 256;
    }

    let prompt = prompt_template.replace("${output}", transcript);
    let model_path = resolve_model_path(app, settings).await?;
    let result = run_llama_server_completion(
        app,
        Path::new(&model_path),
        &prompt,
        &cleanup_settings,
    )
    .await
    .map_err(|err| LocalLlmError { message: err })?;

    info!(
        "Local LLM QA: thread_id={} prompt_kind=cleanup model_path={} tokens_generated={} elapsed_ms={} status=success",
        thread_id,
        model_path,
        result.tokens_generated,
        result.elapsed_ms
    );

    let cleaned = result.text.trim().to_string();
    if cleaned.is_empty() {
        return Err(LocalLlmError {
            message: "Local LLM returned an empty cleanup output".to_string(),
        });
    }

    Ok(cleaned)
}

pub fn render_qa_block(entries: &[QaEntry]) -> String {
    if entries.is_empty() {
        return "(none)".to_string();
    }

    entries
        .iter()
        .map(|entry| {
            format!(
                "---\nQ: {}\nA: {}\n---",
                entry.question.trim(),
                entry.answer.trim()
            )
        })
        .collect::<Vec<String>>()
        .join("\n")
}

pub fn render_prompt_template(
    template: &str,
    transcript: &str,
    qa_block: &str,
    turn_index: Option<i64>,
) -> String {
    let mut prompt = template
        .replace("{{transcript}}", transcript)
        .replace("{{qa_block}}", qa_block);

    if let Some(index) = turn_index {
        prompt = prompt.replace("{{turn_index}}", &index.to_string());
    } else {
        prompt = prompt.replace("{{turn_index}}", "");
    }

    prompt
}

pub fn parse_question_output(raw: &str) -> Result<QuestionPromptOutput, LocalLlmError> {
    let json = extract_first_json_object(raw).ok_or_else(|| LocalLlmError {
        message: format!("No JSON object found in question output: {}", raw.trim()),
    })?;

    let action: QaAction = serde_json::from_str(json).map_err(|err| LocalLlmError {
        message: format!("Invalid question JSON: {err}. JSON was: {json}"),
    })?;

    match action {
        QaAction::Done => Ok(QuestionPromptOutput {
            question: None,
            is_done: true,
        }),
        QaAction::Ask { field, question } => {
            let field_lc = field.trim().to_ascii_lowercase();
            if !ALLOWED_FIELDS.contains(&field_lc.as_str()) {
                return Err(LocalLlmError {
                    message: format!("Unknown field '{field_lc}'"),
                });
            }

            let question = question.trim().to_string();
            if question.is_empty() {
                return Err(LocalLlmError {
                    message: "Empty question".to_string(),
                });
            }

            Ok(QuestionPromptOutput {
                question: Some(question),
                is_done: false,
            })
        }
    }
}

async fn resolve_model_path(
    app: &AppHandle,
    settings: &LocalLlmHelloSettings,
) -> Result<String, LocalLlmError> {
    if let Some(model_path) = settings.model_path.as_ref() {
        let trimmed = model_path.trim();
        if trimmed.is_empty() {
            return Err(LocalLlmError {
                message: "Local LLM model path is empty".to_string(),
            });
        }

        if !Path::new(trimmed).exists() {
            return Err(LocalLlmError {
                message: format!("Local LLM model path not found: {}", trimmed),
            });
        }

        return Ok(trimmed.to_string());
    }

    let model_manager = app.state::<Arc<LlmModelManager>>();
    model_manager
        .resolve_active_model_path()
        .await
        .map(|path| path.to_string_lossy().to_string())
        .map_err(|err| LocalLlmError {
            message: err.to_string(),
        })
}

fn extract_first_json_object(source: &str) -> Option<&str> {
    let bytes = source.as_bytes();
    let mut start: Option<usize> = None;
    let mut depth: i32 = 0;

    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'{' {
            if start.is_none() {
                start = Some(index);
            }
            depth += 1;
        } else if byte == b'}' && start.is_some() {
            depth -= 1;
            if depth == 0 {
                let begin = start.unwrap();
                return std::str::from_utf8(&bytes[begin..=index]).ok();
            }
        }
    }

    None
}
