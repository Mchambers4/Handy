use crate::local_llm::{LocalLlmError, LocalLlmHelloSettings, LocalLlmRunner};
use crate::managers::qa::QaEntry;
use log::{info, warn};

const SENTINEL: &str = "NO_MORE_QUESTIONS";

#[derive(Debug, Clone)]
pub struct QuestionPromptOutput {
    pub question: Option<String>,
    pub is_done: bool,
}

#[derive(Debug, Clone)]
pub struct FinalPromptOutput {
    pub narrative: String,
}

pub fn run_question_prompt(
    runner: &LocalLlmRunner,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    transcript: &str,
    qa_entries: &[QaEntry],
    step_index: i64,
) -> Result<QuestionPromptOutput, LocalLlmError> {
    let qa_block = render_qa_block(qa_entries);
    let prompt = format!(
        "You are assisting with a smoke-test question loop.\n\n\
Transcript:\n{transcript}\n\n\
Q&A:\n{qa_block}\n\n\
Step: {step_index}\n\n\
Return exactly one line:\n\
Q: <single question>\n\
or\n\
NO_MORE_QUESTIONS",
    );

    let result = runner.run_hello(Some(prompt), settings);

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

pub fn run_final_prompt(
    runner: &LocalLlmRunner,
    settings: &LocalLlmHelloSettings,
    thread_id: &str,
    transcript: &str,
    qa_entries: &[QaEntry],
) -> Result<FinalPromptOutput, LocalLlmError> {
    let qa_block = render_qa_block(qa_entries);
    let prompt = format!(
        "Write a short, neutral narrative paragraph from the transcript and Q&A.\n\n\
Transcript:\n{transcript}\n\n\
Q&A:\n{qa_block}\n\n\
Return a single paragraph. Do not invent details.",
    );

    let result = runner.run_hello(Some(prompt), settings);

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
    Ok(FinalPromptOutput {
        narrative: result.text.trim().to_string(),
    })
}

fn render_qa_block(entries: &[QaEntry]) -> String {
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

fn parse_question_output(raw: &str) -> Result<QuestionPromptOutput, LocalLlmError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(LocalLlmError {
            message: "Question prompt output invalid: output was empty".to_string(),
        });
    }

    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if line.eq_ignore_ascii_case(SENTINEL) {
            return Ok(QuestionPromptOutput {
                question: None,
                is_done: true,
            });
        }

        let upper = line.to_ascii_uppercase();
        let question = if let Some(index) = upper.find("Q:") {
            line[index + 2..].trim()
        } else if let Some(index) = upper.find("Q -") {
            line[index + 3..].trim()
        } else if let Some(index) = upper.find("Q-") {
            line[index + 2..].trim()
        } else {
            ""
        };

        if !question.is_empty() {
            return Ok(QuestionPromptOutput {
                question: Some(question.to_string()),
                is_done: false,
            });
        }

        if upper.contains("Q:") || upper.contains("Q -") || upper.contains("Q-") {
            return Err(LocalLlmError {
                message: "Question prompt returned an empty question".to_string(),
            });
        }
    }

    let mut snippet = trimmed.replace('\n', " ");
    snippet = snippet.trim().to_string();
    if snippet.len() > 160 {
        snippet.truncate(160);
        snippet.push_str("...");
    }

    Err(LocalLlmError {
        message: format!(
            "Question prompt output invalid: expected 'Q: <question>' or '{SENTINEL}'. Output was: {snippet}",
        ),
    })
}
