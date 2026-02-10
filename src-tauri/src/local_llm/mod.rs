mod qa;
mod runner;
mod server;

pub use qa::{
    parse_questions_batch, render_qa_block, render_prompt_template, LlmQuestionItem,
    LlmQuestionsBatch, run_cleanup_prompt_server, run_final_prompt_server,
    run_question_prompt_server,
};
pub use runner::{LocalLlmError, LocalLlmHelloSettings, LocalLlmRunner};
pub use server::run_llama_server_completion;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod qa_tests;
