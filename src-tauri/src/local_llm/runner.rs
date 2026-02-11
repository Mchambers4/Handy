use std::ffi::CString;
use std::path::Path;
use std::sync::Once;
use std::time::Instant;

use log::{info, warn};

#[allow(dead_code)]
const DEFAULT_PROMPT: &str = "Say hello from embedded llama.cpp in one sentence.";
#[allow(dead_code)]
const TOKEN_BUFFER_PADDING: usize = 32;
#[allow(dead_code)]
const PIECE_BUFFER_SIZE: usize = 512;

#[allow(dead_code)]
static BACKEND_INIT: Once = Once::new();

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

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LocalLlmHelloResult {
    pub text: String,
    pub tokens_generated: u32,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone)]
pub struct LocalLlmError {
    pub message: String,
}

#[allow(dead_code)]
pub struct LocalLlmRunner;

#[allow(dead_code)]
impl LocalLlmRunner {
    pub fn new() -> Self {
        Self
    }

    pub fn run_hello(
        &self,
        prompt: Option<String>,
        settings: &LocalLlmHelloSettings,
    ) -> Result<LocalLlmHelloResult, LocalLlmError> {
        let model_path = validate_model_path(&settings.model_path)?;
        info!("Local LLM hello: model_path={}", model_path);

        let prompt = prompt.unwrap_or_else(|| DEFAULT_PROMPT.to_string());

        let start = Instant::now();
        let output = unsafe { run_inference(&model_path, &prompt, settings) };
        let elapsed_ms = start.elapsed().as_millis();

        match &output {
            Ok(result) => {
                info!(
                    "Local LLM hello: load_status=success tokens_generated={} elapsed_ms={}",
                    result.tokens_generated, elapsed_ms
                );
            }
            Err(err) => {
                warn!(
                    "Local LLM hello: load_status=failure model_path={} error={}",
                    model_path, err.message
                );
            }
        }

        let output = output?;

        Ok(LocalLlmHelloResult {
            text: output.text,
            tokens_generated: output.tokens_generated,
            elapsed_ms,
        })
    }
}

#[allow(dead_code)]
struct InferenceOutput {
    text: String,
    tokens_generated: u32,
}

#[allow(dead_code)]
struct LlamaContext {
    model: *mut ffi::llama_model,
    ctx: *mut ffi::llama_context,
}

impl Drop for LlamaContext {
    fn drop(&mut self) {
        unsafe {
            if !self.ctx.is_null() {
                ffi::llama_free(self.ctx);
            }
            if !self.model.is_null() {
                ffi::llama_model_free(self.model);
            }
        }
    }
}

#[allow(dead_code)]
unsafe fn run_inference(
    model_path: &str,
    prompt: &str,
    settings: &LocalLlmHelloSettings,
) -> Result<InferenceOutput, LocalLlmError> {
    BACKEND_INIT.call_once(|| {
        ffi::llama_backend_init();
    });

    let model_path = CString::new(model_path).map_err(|_| LocalLlmError {
        message: "Local LLM model path contains null bytes".to_string(),
    })?;

    let prompt_c = CString::new(prompt).map_err(|_| LocalLlmError {
        message: "Prompt contains null bytes".to_string(),
    })?;

    let model_params = ffi::llama_model_default_params();
    let model = ffi::llama_model_load_from_file(model_path.as_ptr(), model_params);
    if model.is_null() {
        return Err(LocalLlmError {
            message: "Failed to load local LLM model".to_string(),
        });
    }

    let ctx_params = ffi::llama_context_default_params();
    let ctx = ffi::llama_init_from_model(model, ctx_params);
    if ctx.is_null() {
        ffi::llama_model_free(model);
        return Err(LocalLlmError {
            message: "Failed to initialize local LLM context".to_string(),
        });
    }

    let _ctx_guard = LlamaContext { model, ctx };
    let vocab = ffi::llama_model_get_vocab(model);
    if vocab.is_null() {
        return Err(LocalLlmError {
            message: "Failed to access local LLM vocabulary".to_string(),
        });
    }

    let (_grammar_c, _grammar_root_c, grammar_sampler) =
        if let Some(grammar) = settings.grammar.as_ref() {
            let grammar_str = CString::new(grammar.as_str()).map_err(|_| LocalLlmError {
                message: "Grammar contains null bytes".to_string(),
            })?;
            let root = settings.grammar_root.as_deref().unwrap_or("root");
            let root_str = CString::new(root).map_err(|_| LocalLlmError {
                message: "Grammar root contains null bytes".to_string(),
            })?;
            let grammar_c = Some(grammar_str);
            let grammar_root_c = Some(root_str);

            let sampler = ffi::handy_llama_sampler_init_grammar(
                vocab,
                grammar_c.as_ref().unwrap().as_ptr(),
                grammar_root_c.as_ref().unwrap().as_ptr(),
            );

            if sampler.is_null() {
                return Err(LocalLlmError {
                    message: "Failed to initialize grammar sampler".to_string(),
                });
            }

            (grammar_c, grammar_root_c, Some(sampler))
        } else {
            (None, None, None)
        };

    let mut tokens = vec![0i32; prompt.len() + TOKEN_BUFFER_PADDING];
    let mut token_count = ffi::llama_tokenize(
        vocab,
        prompt_c.as_ptr(),
        prompt.len() as i32,
        tokens.as_mut_ptr(),
        tokens.len() as i32,
        true,
        false,
    );

    if token_count < 0 {
        let required = (-token_count) as usize;
        tokens.resize(required, 0);
        token_count = ffi::llama_tokenize(
            vocab,
            prompt_c.as_ptr(),
            prompt.len() as i32,
            tokens.as_mut_ptr(),
            tokens.len() as i32,
            true,
            false,
        );
    }

    if token_count <= 0 {
        return Err(LocalLlmError {
            message: "Failed to tokenize prompt".to_string(),
        });
    }

    let token_count = token_count as usize;
    let mut prompt_tokens = tokens[..token_count].to_vec();
    let batch = ffi::llama_batch_get_one(prompt_tokens.as_mut_ptr(), token_count as i32);
    if ffi::llama_decode(ctx, batch) != 0 {
        return Err(LocalLlmError {
            message: "Failed to decode prompt tokens".to_string(),
        });
    }

    let sampler_params = ffi::llama_sampler_chain_default_params();
    let sampler = ffi::llama_sampler_chain_init(sampler_params);
    if sampler.is_null() {
        return Err(LocalLlmError {
            message: "Failed to initialize sampler".to_string(),
        });
    }

    if let Some(grammar_sampler) = grammar_sampler {
        ffi::llama_sampler_chain_add(sampler, grammar_sampler);
        ffi::llama_sampler_chain_add(sampler, ffi::llama_sampler_init_greedy());
    } else {
        ffi::llama_sampler_chain_add(sampler, ffi::llama_sampler_init_top_p(settings.top_p, 1));
        ffi::llama_sampler_chain_add(sampler, ffi::llama_sampler_init_temp(settings.temperature));
        ffi::llama_sampler_chain_add(
            sampler,
            ffi::llama_sampler_init_dist(ffi::LLAMA_DEFAULT_SEED),
        );
    }

    let mut output = String::new();
    let mut generated = 0u32;

    for _ in 0..settings.max_tokens {
        let mut had_exception: i32 = 0;
        let token = ffi::handy_llama_sampler_sample(sampler, ctx, -1, &mut had_exception);
        if had_exception != 0 {
            ffi::llama_sampler_free(sampler);
            return Err(LocalLlmError {
                message: "Local LLM sampler threw an exception".to_string(),
            });
        }
        if token == ffi::LLAMA_TOKEN_NULL {
            break;
        }

        if ffi::llama_vocab_is_eog(vocab, token) {
            break;
        }

        let mut buffer = vec![0u8; PIECE_BUFFER_SIZE];
        let piece_len = ffi::llama_token_to_piece(
            vocab,
            token,
            buffer.as_mut_ptr() as *mut i8,
            buffer.len() as i32,
            0,
            true,
        );

        if piece_len > 0 {
            let bytes = &buffer[..piece_len as usize];
            output.push_str(&String::from_utf8_lossy(bytes));
        }

        if settings.stop_on_newline {
            if let Some(index) = output.find('\n') {
                output.truncate(index);
                break;
            }
        }

        ffi::llama_sampler_accept(sampler, token);
        let mut token_value = token;
        let next_batch = ffi::llama_batch_get_one(&mut token_value as *mut i32, 1);
        if ffi::llama_decode(ctx, next_batch) != 0 {
            break;
        }

        generated += 1;
    }

    ffi::llama_sampler_free(sampler);

    Ok(InferenceOutput {
        text: output,
        tokens_generated: generated,
    })
}

#[allow(dead_code)]
pub(crate) fn validate_model_path(model_path: &Option<String>) -> Result<String, LocalLlmError> {
    let model_path = model_path.as_ref().ok_or_else(|| LocalLlmError {
        message: "Local LLM model path is not set".to_string(),
    })?;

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

    Ok(trimmed.to_string())
}

#[allow(dead_code, non_camel_case_types)]
mod ffi {
    use std::os::raw::{c_char, c_int, c_uint, c_void};

    pub const LLAMA_DEFAULT_SEED: u32 = 0xFFFFFFFF;
    pub const LLAMA_TOKEN_NULL: i32 = -1;

    #[repr(C)]
    pub struct llama_vocab {
        _private: [u8; 0],
    }
    #[repr(C)]
    pub struct llama_model {
        _private: [u8; 0],
    }
    #[repr(C)]
    pub struct llama_context {
        _private: [u8; 0],
    }
    #[repr(C)]
    pub struct llama_sampler {
        _private: [u8; 0],
    }

    pub type ggml_backend_dev_t = *mut c_void;
    pub type ggml_backend_buffer_type_t = *mut c_void;
    pub type ggml_backend_sched_eval_callback = Option<unsafe extern "C" fn()>;
    pub type ggml_abort_callback = Option<unsafe extern "C" fn()>;
    pub type ggml_type = i32;

    pub type llama_progress_callback = Option<unsafe extern "C" fn(f32, *mut c_void) -> bool>;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_model_kv_override {
        pub tag: i32,
        pub key: [c_char; 128],
        pub val: llama_model_kv_override_value,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub union llama_model_kv_override_value {
        pub val_i64: i64,
        pub val_f64: f64,
        pub val_bool: bool,
        pub val_str: [c_char; 128],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_model_tensor_buft_override {
        pub pattern: *const c_char,
        pub buft: ggml_backend_buffer_type_t,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_model_params {
        pub devices: *mut ggml_backend_dev_t,
        pub tensor_buft_overrides: *const llama_model_tensor_buft_override,
        pub n_gpu_layers: c_int,
        pub split_mode: c_int,
        pub main_gpu: c_int,
        pub tensor_split: *const f32,
        pub progress_callback: llama_progress_callback,
        pub progress_callback_user_data: *mut c_void,
        pub kv_overrides: *const llama_model_kv_override,
        pub vocab_only: bool,
        pub use_mmap: bool,
        pub use_direct_io: bool,
        pub use_mlock: bool,
        pub check_tensors: bool,
        pub use_extra_bufts: bool,
        pub no_host: bool,
        pub no_alloc: bool,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_sampler_seq_config {
        pub seq_id: i32,
        pub sampler: *mut llama_sampler,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_context_params {
        pub n_ctx: c_uint,
        pub n_batch: c_uint,
        pub n_ubatch: c_uint,
        pub n_seq_max: c_uint,
        pub n_threads: c_int,
        pub n_threads_batch: c_int,
        pub rope_scaling_type: c_int,
        pub pooling_type: c_int,
        pub attention_type: c_int,
        pub flash_attn_type: c_int,
        pub rope_freq_base: f32,
        pub rope_freq_scale: f32,
        pub yarn_ext_factor: f32,
        pub yarn_attn_factor: f32,
        pub yarn_beta_fast: f32,
        pub yarn_beta_slow: f32,
        pub yarn_orig_ctx: c_uint,
        pub defrag_thold: f32,
        pub cb_eval: ggml_backend_sched_eval_callback,
        pub cb_eval_user_data: *mut c_void,
        pub type_k: ggml_type,
        pub type_v: ggml_type,
        pub abort_callback: ggml_abort_callback,
        pub abort_callback_data: *mut c_void,
        pub embeddings: bool,
        pub offload_kqv: bool,
        pub no_perf: bool,
        pub op_offload: bool,
        pub swa_full: bool,
        pub kv_unified: bool,
        pub samplers: *mut llama_sampler_seq_config,
        pub n_samplers: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_sampler_chain_params {
        pub no_perf: bool,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct llama_batch {
        pub n_tokens: c_int,
        pub token: *mut i32,
        pub embd: *mut f32,
        pub pos: *mut i32,
        pub n_seq_id: *mut c_int,
        pub seq_id: *mut *mut i32,
        pub logits: *mut i8,
    }

    extern "C" {
        pub fn llama_backend_init();
        pub fn llama_model_default_params() -> llama_model_params;
        pub fn llama_context_default_params() -> llama_context_params;
        pub fn llama_sampler_chain_default_params() -> llama_sampler_chain_params;

        pub fn llama_model_load_from_file(
            path_model: *const c_char,
            params: llama_model_params,
        ) -> *mut llama_model;
        pub fn llama_model_free(model: *mut llama_model);
        pub fn llama_init_from_model(
            model: *mut llama_model,
            params: llama_context_params,
        ) -> *mut llama_context;
        pub fn llama_free(ctx: *mut llama_context);
        pub fn llama_model_get_vocab(model: *const llama_model) -> *const llama_vocab;

        pub fn llama_tokenize(
            vocab: *const llama_vocab,
            text: *const c_char,
            text_len: c_int,
            tokens: *mut i32,
            n_tokens_max: c_int,
            add_special: bool,
            parse_special: bool,
        ) -> c_int;

        pub fn llama_token_to_piece(
            vocab: *const llama_vocab,
            token: i32,
            buf: *mut c_char,
            length: c_int,
            lstrip: c_int,
            special: bool,
        ) -> c_int;

        pub fn llama_vocab_is_eog(vocab: *const llama_vocab, token: i32) -> bool;

        pub fn llama_batch_get_one(tokens: *mut i32, n_tokens: c_int) -> llama_batch;
        pub fn llama_decode(ctx: *mut llama_context, batch: llama_batch) -> c_int;

        pub fn llama_sampler_chain_init(params: llama_sampler_chain_params) -> *mut llama_sampler;
        pub fn llama_sampler_chain_add(chain: *mut llama_sampler, sampler: *mut llama_sampler);
        pub fn llama_sampler_init_top_p(p: f32, min_keep: usize) -> *mut llama_sampler;
        pub fn llama_sampler_init_temp(t: f32) -> *mut llama_sampler;
        pub fn llama_sampler_init_grammar(
            vocab: *const llama_vocab,
            grammar_str: *const c_char,
            grammar_root: *const c_char,
        ) -> *mut llama_sampler;
        pub fn handy_llama_sampler_init_grammar(
            vocab: *const llama_vocab,
            grammar_str: *const c_char,
            grammar_root: *const c_char,
        ) -> *mut llama_sampler;
        pub fn handy_llama_sampler_sample(
            sampler: *mut llama_sampler,
            ctx: *mut llama_context,
            idx: c_int,
            had_exception: *mut c_int,
        ) -> i32;
        pub fn llama_sampler_init_greedy() -> *mut llama_sampler;
        pub fn llama_sampler_init_dist(seed: u32) -> *mut llama_sampler;
        pub fn llama_sampler_sample(
            sampler: *mut llama_sampler,
            ctx: *mut llama_context,
            idx: c_int,
        ) -> i32;
        pub fn llama_sampler_accept(sampler: *mut llama_sampler, token: i32);
        pub fn llama_sampler_free(sampler: *mut llama_sampler);
    }
}
