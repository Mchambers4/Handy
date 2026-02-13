use super::tts::TtsManager;

#[test]
fn normalize_huggingface_blob_url_to_resolve_url() {
    let blob_url = "https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/joe/medium/en_US-joe-medium.onnx";

    let normalized = TtsManager::normalize_model_download_url(blob_url).expect("normalize url");

    assert!(normalized.contains("/resolve/main/"));
    assert!(!normalized.contains("/blob/main/"));
}

#[test]
fn validate_model_download_url_accepts_trusted_hosts_and_https_only() {
    let blob_handy_url = "https://blob.handy.computer/piper/piper-en-us-amy-low.onnx";
    let huggingface_url =
        "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/joe/medium/en_US-joe-medium.onnx";
    let insecure_url = "http://blob.handy.computer/piper/piper-en-us-amy-low.onnx";
    let untrusted_url = "https://example.com/model.onnx";

    assert!(TtsManager::validate_model_download_url(blob_handy_url).is_ok());
    assert!(TtsManager::validate_model_download_url(huggingface_url).is_ok());
    assert!(TtsManager::validate_model_download_url(insecure_url).is_err());
    assert!(TtsManager::validate_model_download_url(untrusted_url).is_err());
}

#[test]
fn build_download_progress_computes_transition_percentages() {
    let start = TtsManager::build_download_progress("piper-en-us-joe-medium", 0, 100);
    let midpoint = TtsManager::build_download_progress("piper-en-us-joe-medium", 50, 100);
    let complete = TtsManager::build_download_progress("piper-en-us-joe-medium", 100, 100);

    assert_eq!(start.percentage, 0.0);
    assert_eq!(midpoint.percentage, 50.0);
    assert_eq!(complete.percentage, 100.0);
}