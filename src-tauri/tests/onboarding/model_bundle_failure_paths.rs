#[allow(dead_code)]
#[path = "../../src/managers/model_bundle.rs"]
mod model_bundle;

use model_bundle::{ModelBundleInstallPhase, ModelBundleManager};

#[test]
fn classify_auth_failure_as_non_retryable_requesting_url() {
    let classified = ModelBundleManager::classify_error(
        ModelBundleInstallPhase::RequestingUrl,
        "Key invalid or expired",
    );

    assert_eq!(classified.phase, "requesting_url");
    assert_eq!(classified.error_code, "auth_invalid_key");
    assert!(!classified.retryable);
}

#[test]
fn classify_network_failure_as_retryable_download() {
    let classified =
        ModelBundleManager::classify_error(ModelBundleInstallPhase::Downloading, "network timeout");

    assert_eq!(classified.phase, "downloading");
    assert_eq!(classified.error_code, "download_network_failure");
    assert!(classified.retryable);
}

#[test]
fn classify_extract_failure_as_retryable_extract() {
    let classified = ModelBundleManager::classify_error(
        ModelBundleInstallPhase::Extracting,
        "Unsafe archive entry path: ../escape.txt",
    );

    assert_eq!(classified.phase, "extracting");
    assert_eq!(classified.error_code, "extract_invalid_archive");
    assert!(classified.retryable);
}

#[test]
fn classify_validation_failure_as_non_retryable_validation() {
    let classified = ModelBundleManager::classify_error(
        ModelBundleInstallPhase::Validating,
        "Missing required folder: llm_models",
    );

    assert_eq!(classified.phase, "validating");
    assert_eq!(classified.error_code, "validation_missing_folder");
    assert!(!classified.retryable);
}
