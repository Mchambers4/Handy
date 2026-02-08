mod qa;
mod runner;

pub use runner::{
    LocalLlmError,
    LocalLlmHelloResult,
    LocalLlmHelloSettings,
    LocalLlmRunner,
};
pub use qa::{run_final_prompt, run_question_prompt, FinalPromptOutput, QuestionPromptOutput};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod qa_tests;
