#[cfg(feature = "internal-llm")]
use once_cell::sync::Lazy;
#[cfg(feature = "internal-llm")]
use std::sync::Arc;
#[cfg(feature = "internal-llm")]
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

#[cfg(feature = "internal-llm")]
static LLM_INFERENCE_SEMAPHORE: Lazy<Arc<Semaphore>> = Lazy::new(|| Arc::new(Semaphore::new(1)));

#[cfg(feature = "internal-llm")]
pub async fn acquire_llm_inference_permit() -> OwnedSemaphorePermit {
    LLM_INFERENCE_SEMAPHORE
        .clone()
        .acquire_owned()
        .await
        .expect("LLM inference semaphore closed")
}
