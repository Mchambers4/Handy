use super::qa::{parse_questions_batch, render_prompt_template, run_question_prompt};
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
    let question_prompt = default_prompts
        .post_process_prompts
        .iter()
        .find(|prompt| prompt.id == "qa")
        .map(|prompt| prompt.prompt.clone())
        .unwrap_or_default();

    let result = run_question_prompt(
        &runner,
        &settings,
        "thread-1",
        &question_prompt,
        transcript,
        transcript,
        "",
        &qa_entries,
        "",
        "",
        "",
        "",
    );
    let err = result.expect_err("expected missing model path error");
    assert!(err.message.contains("model path"));
}

#[test]
fn parse_questions_batch_allows_empty() {
    let raw = r#"{"questions":[]}"#;
    let batch = parse_questions_batch(raw);
    assert!(batch.questions.is_empty());
}

#[test]
fn parse_questions_batch_allows_single_question() {
    let raw = r#"{"questions":[{"field":"location","question":"Where did this happen?"}]}"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 1);
    assert_eq!(batch.questions[0].field, "location");
}

#[test]
fn parse_questions_batch_allows_more_than_three_questions() {
    let raw = r#"{"questions":[
        {"field":"location","question":"Where did this happen?"},
        {"field":"datetime","question":"When did this occur?"},
        {"field":"outcome","question":"What was the outcome?"},
        {"field":"people","question":"Who was involved?"}
    ]}"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 4);
}

#[test]
fn parse_questions_batch_coerces_unknown_fields_to_reason() {
    let raw = r#"{"questions":[{"field":"invalid","question":"What happened?"}]}"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 1);
    assert_eq!(batch.questions[0].field, "reason");
}

#[test]
fn parse_questions_batch_allows_additional_root_keys() {
    let raw = r#"{"questions":[{"field":"location","question":"Where did this happen?"}],"meta":{"turn":1}}"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 1);
    assert_eq!(batch.questions[0].field, "location");
}

#[test]
fn parse_questions_batch_allows_array_payload() {
    let raw = r#"[{"field":"datetime","question":"When did this occur?"}]"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 1);
    assert_eq!(batch.questions[0].field, "datetime");
}

#[test]
fn parse_questions_batch_allows_additional_item_keys() {
    let raw =
        r#"{"questions":[{"field":"people","question":"Who was involved?","priority":"high"}]}"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 1);
    assert_eq!(batch.questions[0].field, "people");
}

#[test]
fn parse_questions_batch_coerces_constraint_field_to_reason() {
    let raw = r#"{"questions":[{"field":"constraint","question":"What constraints apply?"}]}"#;
    let batch = parse_questions_batch(raw);
    assert_eq!(batch.questions.len(), 1);
    assert_eq!(batch.questions[0].field, "reason");
}

#[test]
fn render_prompt_template_supports_cleaned_transcript_tag() {
    let template = "Transcript: {{transcript}}\nCleaned: {{cleaned_transcript}}\nQ&A: {{qa_block}}";
    let rendered = render_prompt_template(
        template,
        "raw transcript",
        "cleaned transcript",
        "(none)",
        "",
        "",
        "",
        "",
        "",
    );

    assert!(rendered.contains("Transcript: raw transcript"));
    assert!(rendered.contains("Cleaned: cleaned transcript"));
    assert!(rendered.contains("Q&A: (none)"));
}

#[test]
fn render_prompt_template_supports_agency_and_jurisdiction_tags() {
    let template = "Agency: {{agency}}\nJurisdiction: {{jurisdiction}}";
    let rendered = render_prompt_template(
        template,
        "",
        "",
        "",
        "",
        "",
        "",
        "Metro PD",
        "District 12",
    );

    assert!(rendered.contains("Agency: Metro PD"));
    assert!(rendered.contains("Jurisdiction: District 12"));
}
