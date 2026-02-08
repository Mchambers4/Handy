mod qa;
mod runner;
mod server;

pub use runner::{
    LocalLlmError,
    LocalLlmHelloResult,
    LocalLlmHelloSettings,
    LocalLlmRunner,
};
pub use server::{run_llama_server_completion, LlamaServerCompletion};
pub use qa::{run_final_prompt, run_question_prompt, FinalPromptOutput, QuestionPromptOutput};
pub use qa::{run_final_prompt_server, run_question_prompt_server};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod qa_tests;
