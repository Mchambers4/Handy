#[allow(dead_code)]
#[path = "../../src/managers/model_bundle.rs"]
mod model_bundle;

use model_bundle::{ModelBundleInstallAttempt, ModelBundleInstallPhase, ModelBundleManager};

#[test]
fn bounded_retries_exhaust_then_allow_redownload_reset() {
    let mut attempt =
        ModelBundleInstallAttempt::new("corr-1".to_string(), Some("latest".to_string()));

    assert!(attempt.can_retry_phase(ModelBundleInstallPhase::Downloading));

    attempt.increment_retry_for_phase(ModelBundleInstallPhase::Downloading);
    attempt.increment_retry_for_phase(ModelBundleInstallPhase::Downloading);
    attempt.increment_retry_for_phase(ModelBundleInstallPhase::Downloading);

    assert!(!attempt.can_retry_phase(ModelBundleInstallPhase::Downloading));

    attempt.reset_for_redownload();

    assert_eq!(attempt.state, ModelBundleInstallPhase::RequestingUrl);
    assert!(attempt.can_retry_phase(ModelBundleInstallPhase::Downloading));
    assert_eq!(
        attempt.retry_count_for_phase(ModelBundleInstallPhase::Downloading),
        0
    );
}

#[test]
fn classify_after_retry_exhaustion_is_non_retryable() {
    let mut attempt =
        ModelBundleInstallAttempt::new("corr-2".to_string(), Some("latest".to_string()));
    attempt.increment_retry_for_phase(ModelBundleInstallPhase::Extracting);
    attempt.increment_retry_for_phase(ModelBundleInstallPhase::Extracting);
    attempt.increment_retry_for_phase(ModelBundleInstallPhase::Extracting);

    let classified = ModelBundleManager::classify_error_with_attempt(
        &attempt,
        ModelBundleInstallPhase::Extracting,
        "corrupt zip",
    );

    assert_eq!(classified.error_code, "extract_invalid_archive");
    assert!(!classified.retryable);
}
