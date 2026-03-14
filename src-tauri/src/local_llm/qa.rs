use crate::local_llm::{run_llama_server_completion, LocalLlmError, LocalLlmHelloSettings};
#[cfg(feature = "internal-llm")]
use crate::local_llm::LocalLlmRunner;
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

#[derive(Debug, Clone, Deserialize)]
pub struct LlmQuestionsBatch {
    pub questions: Vec<LlmQuestionItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LlmQuestionItem {
    pub field: String,
    pub question: String,
}

#[derive(Debug, Clone)]
pub struct FinalPromptOutput {
    pub narrative: String,
}

#[cfg(feature = "internal-llm")]
#[allow(dead_code)]
pub fn run_question_prompt(
    runner: &LocalLlmRunner,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    cleaned_transcript: &str,
    transcript_json: &str,
    qa_entries: &[QaEntry],
    username: &str,
    rank: &str,
    agency: &str,
    jurisdiction: &str,
) -> Result<LlmQuestionsBatch, LocalLlmError> {
    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        cleaned_transcript,
        &qa_block,
        transcript_json,
        username,
        rank,
        agency,
        jurisdiction,
    );

    let mut question_settings = settings.clone();
    question_settings.temperature = 0.0;
    question_settings.top_p = 1.0;
    question_settings.max_tokens = 192;
    question_settings.stop_on_newline = false;
    question_settings.grammar = None;
    question_settings.grammar_root = None;

    let result = runner.run_hello(Some(prompt), &question_settings);

    match &result {
        Ok(output) => {
            info!(
                "Local LLM QA: thread_id={} prompt_kind=questions_batch model_path={} tokens_generated={} elapsed_ms={} status=success",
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
                "Local LLM QA: thread_id={} prompt_kind=questions_batch model_path={} status=failure error={}",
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
    Ok(parse_questions_batch(&result.text))
}

pub async fn run_question_prompt_server(
    app: &AppHandle,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    cleaned_transcript: &str,
    transcript_json: &str,
    qa_entries: &[QaEntry],
    username: &str,
    rank: &str,
    agency: &str,
    jurisdiction: &str,
) -> Result<LlmQuestionsBatch, LocalLlmError> {
    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        cleaned_transcript,
        &qa_block,
        transcript_json,
        username,
        rank,
        agency,
        jurisdiction,
    );

    let mut question_settings = settings.clone();
    question_settings.temperature = 0.0;
    question_settings.top_p = 1.0;
    question_settings.max_tokens = 192;
    question_settings.stop_on_newline = false;
    question_settings.grammar = None;
    question_settings.grammar_root = None;

    let model_path = resolve_model_path(app, settings).await?;
    let result =
        run_llama_server_completion(app, Path::new(&model_path), &prompt, &question_settings)
            .await
            .map_err(|err| LocalLlmError { message: err })?;

    info!(
        "Local LLM QA: thread_id={} prompt_kind=questions_batch model_path={} tokens_generated={} elapsed_ms={} status=success",
        thread_id,
        model_path,
        result.tokens_generated,
        result.elapsed_ms
    );

    info!(
        "Local LLM QA raw response: thread_id={} prompt_kind=questions_batch text={}",
        thread_id, result.text
    );

    Ok(parse_questions_batch(&result.text))
}

#[cfg(feature = "internal-llm")]
#[allow(dead_code)]
pub fn run_final_prompt(
    runner: &LocalLlmRunner,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    prompt_template: &str,
    transcript: &str,
    cleaned_transcript: &str,
    transcript_json: &str,
    qa_entries: &[QaEntry],
    username: &str,
    rank: &str,
    agency: &str,
    jurisdiction: &str,
) -> Result<FinalPromptOutput, LocalLlmError> {
    let mut final_settings = settings.clone();
    if final_settings.max_tokens < 256 {
        final_settings.max_tokens = 256;
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        cleaned_transcript,
        &qa_block,
        transcript_json,
        username,
        rank,
        agency,
        jurisdiction,
    );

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
    cleaned_transcript: &str,
    transcript_json: &str,
    qa_entries: &[QaEntry],
    username: &str,
    rank: &str,
    agency: &str,
    jurisdiction: &str,
) -> Result<FinalPromptOutput, LocalLlmError> {
    let mut final_settings = settings.clone();
    if final_settings.max_tokens < 256 {
        final_settings.max_tokens = 256;
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        cleaned_transcript,
        &qa_block,
        transcript_json,
        username,
        rank,
        agency,
        jurisdiction,
    );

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
    qa_entries: &[QaEntry],
    username: &str,
    rank: &str,
    agency: &str,
    jurisdiction: &str,
) -> Result<String, LocalLlmError> {
    let mut cleanup_settings = settings.clone();
    if cleanup_settings.max_tokens < 256 {
        cleanup_settings.max_tokens = 256;
    }

    let qa_block = render_qa_block(qa_entries);
    let prompt = render_prompt_template(
        prompt_template,
        transcript,
        transcript,
        &qa_block,
        "",
        username,
        rank,
        agency,
        jurisdiction,
    );
    let model_path = resolve_model_path(app, settings).await?;
    let result =
        run_llama_server_completion(app, Path::new(&model_path), &prompt, &cleanup_settings)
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
    cleaned_transcript: &str,
    qa_block: &str,
    transcript_json: &str,
    username: &str,
    rank: &str,
    agency: &str,
    jurisdiction: &str,
) -> String {
    template
        .replace("{{transcript}}", transcript)
        .replace("{{output}}", transcript)
        .replace("${output}", transcript)
        .replace("{{cleaned_transcript}}", cleaned_transcript)
        .replace("{{transcript_json}}", transcript_json)
        .replace("{{qa_block}}", qa_block)
        .replace("{{turn_index}}", "")
        .replace("{{username}}", username)
        .replace("{{rank}}", rank)
        .replace("{{agency}}", agency)
        .replace("{{jurisdiction}}", jurisdiction)
}

pub fn parse_questions_batch(raw: &str) -> LlmQuestionsBatch {
    let json = match extract_first_json_object(raw) {
        Some(json) => json,
        None => {
            warn!(
                "Invalid question batch JSON: missing object. Expected {{\"questions\":[{{\"field\":...,\"question\":...}}]}}. Raw was: {}",
                raw.trim()
            );
            return LlmQuestionsBatch {
                questions: Vec::new(),
            };
        }
    };

    let value: serde_json::Value = match serde_json::from_str(json) {
        Ok(value) => value,
        Err(err) => {
            warn!(
                "Invalid question batch JSON: {err}. Expected {{\"questions\":[{{\"field\":...,\"question\":...}}]}}. JSON was: {json}"
            );
            return LlmQuestionsBatch {
                questions: Vec::new(),
            };
        }
    };

    let questions_value = match &value {
        serde_json::Value::Object(object) => match object.get("questions") {
            Some(questions) => questions,
            None => {
                warn!("Invalid question batch JSON: missing 'questions' array. JSON was: {json}");
                return LlmQuestionsBatch {
                    questions: Vec::new(),
                };
            }
        },
        serde_json::Value::Array(_) => &value,
        _ => {
            warn!(
                "Invalid question batch JSON: expected object or array payload. JSON was: {json}"
            );
            return LlmQuestionsBatch {
                questions: Vec::new(),
            };
        }
    };

    let items = match questions_value.as_array() {
        Some(items) => items,
        None => {
            warn!("Invalid question batch JSON: 'questions' is not an array. JSON was: {json}");
            return LlmQuestionsBatch {
                questions: Vec::new(),
            };
        }
    };

    let mut questions = Vec::new();
    for item in items {
        if !item.is_object() {
            continue;
        }

        if let Some(obj) = item.as_object() {
            if !obj.contains_key("field") || !obj.contains_key("question") {
                continue;
            }
        }

        let parsed: Result<LlmQuestionItem, _> = serde_json::from_value(item.clone());
        let mut parsed = match parsed {
            Ok(parsed) => parsed,
            Err(_) => continue,
        };

        let field_lc = parsed.field.trim().to_ascii_lowercase();
        if ALLOWED_FIELDS.contains(&field_lc.as_str()) {
            parsed.field = field_lc;
        } else {
            warn!(
                "Question batch contains unknown field '{}' ; coercing to 'reason'",
                parsed.field
            );
            parsed.field = "reason".to_string();
        }

        let question = parsed.question.trim().to_string();
        if question.is_empty() {
            continue;
        }
        parsed.question = question;

        questions.push(parsed);
    }

    LlmQuestionsBatch { questions }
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
