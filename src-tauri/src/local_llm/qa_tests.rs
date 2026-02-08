use super::qa::run_question_prompt;
use super::{LocalLlmHelloSettings, LocalLlmRunner};
use crate::managers::qa::QaEntry;
use crate::settings::get_default_settings;

#[test]
fn question_prompt_errors_on_missing_model_path() {
    let runner = LocalLlmRunner::new();
    let settings = LocalLlmHelloSettings {
        model_path: None,
        max_tokens: 4,
        temperature: 0.1,
        top_p: 0.9,
        stop_on_newline: false,
        grammar: None,
        grammar_root: None,
    };
    let transcript = "Sample transcript";
    let qa_entries: Vec<QaEntry> = Vec::new();
    let default_prompts = get_default_settings();

    let result = run_question_prompt(
        &runner,
        &settings,
        "thread-1",
        &default_prompts.qa_question_prompt,
        transcript,
        &qa_entries,
        0,
    );
    let err = result.expect_err("expected missing model path error");
    assert!(err.message.contains("model path"));
}
