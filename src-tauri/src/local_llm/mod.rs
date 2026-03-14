mod qa;
#[cfg(feature = "internal-llm")]
mod runner;
#[cfg(not(feature = "internal-llm"))]
mod runner_stub;
#[cfg(feature = "internal-llm")]
mod runtime;
#[cfg(feature = "internal-llm")]
mod server;
#[cfg(not(feature = "internal-llm"))]
mod server_stub;

pub use qa::{
    parse_questions_batch, render_prompt_template, render_qa_block, run_cleanup_prompt_server,
    run_final_prompt_server, run_question_prompt_server, LlmQuestionItem, LlmQuestionsBatch,
};
#[cfg(feature = "internal-llm")]
#[allow(unused_imports)]
pub use runner::{LocalLlmError, LocalLlmHelloSettings, LocalLlmRunner};
#[cfg(not(feature = "internal-llm"))]
#[allow(unused_imports)]
pub use runner_stub::{LocalLlmError, LocalLlmHelloSettings, LocalLlmRunner};

#[cfg(feature = "internal-llm")]
pub use server::run_llama_server_completion;
#[cfg(not(feature = "internal-llm"))]
pub use server_stub::run_llama_server_completion;

#[cfg(feature = "internal-llm")]
#[allow(unused_imports)]
pub use server::get_llama_server_status;
#[cfg(not(feature = "internal-llm"))]
#[allow(unused_imports)]
pub use server_stub::get_llama_server_status;

#[cfg(feature = "internal-llm")]
pub use server::prewarm_llama_server;
#[cfg(not(feature = "internal-llm"))]
pub use server_stub::prewarm_llama_server;

#[cfg(feature = "internal-llm")]
pub use server::shutdown_llama_server_on_exit;
#[cfg(not(feature = "internal-llm"))]
pub use server_stub::shutdown_llama_server_on_exit;

#[cfg(feature = "internal-llm")]
pub use runtime::prepare_llama_server_binary_for_spawn;

#[cfg(all(test, feature = "internal-llm"))]
mod tests;

#[cfg(all(test, feature = "internal-llm"))]
mod qa_tests;
