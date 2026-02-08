use once_cell::sync::Lazy;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

static LLM_INFERENCE_SEMAPHORE: Lazy<Arc<Semaphore>> =
    Lazy::new(|| Arc::new(Semaphore::new(1)));

pub async fn acquire_llm_inference_permit() -> OwnedSemaphorePermit {
    LLM_INFERENCE_SEMAPHORE
        .clone()
        .acquire_owned()
        .await
        .expect("LLM inference semaphore closed")
}
