#[allow(dead_code)]
#[path = "../../src/managers/model_bundle.rs"]
mod model_bundle;

use model_bundle::{
    InstallModelBundleResponse, InstalledFolders, ModelBundleInstallPhase, ModelBundleManager,
    ModelBundleProgressPayload,
};

#[test]
fn download_progress_payload_contains_expected_fields() {
    let payload = ModelBundleProgressPayload {
        correlation_id: "corr-1".to_string(),
        phase: "download".to_string(),
        downloaded_bytes: Some(512),
        total_bytes: Some(1024),
        percent: Some(50.0),
        speed_bps: Some(128.0),
        eta_seconds: Some(4.0),
        current_file: None,
        extracted_count: None,
        total_count: None,
    };

    let value = serde_json::to_value(payload).expect("serialize progress");
    assert_eq!(value["correlationId"], "corr-1");
    assert_eq!(value["phase"], "download");
    assert_eq!(value["downloadedBytes"], 512);
    assert_eq!(value["totalBytes"], 1024);
    assert_eq!(value["percent"], 50.0);
}

#[test]
fn model_bundle_error_payload_contains_expected_fields() {
    let payload = ModelBundleManager::classify_error(
        ModelBundleInstallPhase::RequestingUrl,
        "Key invalid or expired",
    );

    let value = serde_json::to_value(payload).expect("serialize error payload");
    assert_eq!(value["phase"], "requesting_url");
    assert_eq!(value["errorCode"], "auth_invalid_key");
    assert_eq!(value["retryable"], false);
}

#[test]
fn installed_payload_contains_version_and_folders() {
    let response = InstallModelBundleResponse {
        correlation_id: "corr-2".to_string(),
        version: "2026.02.15".to_string(),
        app_data_dir: "C:/app-data".to_string(),
        folders: InstalledFolders {
            models: "C:/app-data/models".to_string(),
            tts_models: "C:/app-data/tts_models".to_string(),
            llm_models: "C:/app-data/llm_models".to_string(),
        },
        cleanup_deleted: Some(true),
    };

    let value = serde_json::to_value(response).expect("serialize install response");
    assert_eq!(value["version"], "2026.02.15");
    assert_eq!(value["appDataDir"], "C:/app-data");
    assert_eq!(value["folders"]["models"], "C:/app-data/models");
    assert_eq!(value["folders"]["ttsModels"], "C:/app-data/tts_models");
    assert_eq!(value["folders"]["llmModels"], "C:/app-data/llm_models");
}
