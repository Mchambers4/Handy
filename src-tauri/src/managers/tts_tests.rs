use super::tts::{ExternalSynthesisResponse, ExternalTokenCacheEntry, TtsManager};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

fn sidecar_config_path(model_path: &PathBuf) -> PathBuf {
    PathBuf::from(format!("{}.json", model_path.to_string_lossy()))
}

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

#[test]
fn piper_smoke_generates_and_cleans_wav_when_available() {
    let piper_available = Command::new("piper")
        .arg("--help")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);

    if !piper_available {
        eprintln!("Skipping Piper smoke test: 'piper' executable not available");
        return;
    }

    let model_path = match std::env::var("HANDY_PIPER_SMOKE_MODEL") {
        Ok(path) => PathBuf::from(path),
        Err(_) => {
            eprintln!(
                "Skipping Piper smoke test: set HANDY_PIPER_SMOKE_MODEL to a valid .onnx model path"
            );
            return;
        }
    };

    if !model_path.exists() {
        eprintln!(
            "Skipping Piper smoke test: model file does not exist at {}",
            model_path.display()
        );
        return;
    }

    let config_path = sidecar_config_path(&model_path);
    if !config_path.exists() {
        eprintln!(
            "Skipping Piper smoke test: config file does not exist at {}",
            config_path.display()
        );
        return;
    }

    let wav_path = std::env::temp_dir().join(format!(
        "handy-tts-smoke-{}.wav",
        chrono::Utc::now().timestamp_millis()
    ));

    TtsManager::run_piper_cli_to_wav("Smoke test sentence", &model_path, &config_path, &wav_path)
        .expect("piper smoke generation");

    assert!(wav_path.exists(), "Expected output WAV to exist");

    fs::remove_file(&wav_path).expect("cleanup wav");
    assert!(!wav_path.exists(), "Expected output WAV to be removed");
}

#[test]
fn piper_generation_failure_is_non_blocking_and_returns_error() {
    let piper_available = Command::new("piper")
        .arg("--help")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);

    if !piper_available {
        eprintln!("Skipping non-blocking failure test: 'piper' executable not available");
        return;
    }

    let missing_model_path = PathBuf::from("this/path/does/not/exist/model.onnx");
    let missing_config_path = PathBuf::from("this/path/does/not/exist/model.onnx.json");
    let wav_path = std::env::temp_dir().join(format!(
        "handy-tts-failure-{}.wav",
        chrono::Utc::now().timestamp_millis()
    ));

    let start = Instant::now();
    let result = TtsManager::run_piper_cli_to_wav(
        "This should fail quickly",
        &missing_model_path,
        &missing_config_path,
        &wav_path,
    );
    let elapsed = start.elapsed();

    assert!(result.is_err(), "Expected failure for missing model path");
    assert!(
        elapsed.as_secs_f32() < 5.0,
        "Expected failure path to be non-blocking"
    );
    assert!(!wav_path.exists(), "No output file should be created on failure");
}

#[test]
fn cold_start_latency_benchmark_meets_sc001_when_enabled() {
    if std::env::var("HANDY_PIPER_LATENCY_BENCH").ok().as_deref() != Some("1") {
        eprintln!("Skipping cold start latency benchmark: set HANDY_PIPER_LATENCY_BENCH=1");
        return;
    }

    let piper_available = Command::new("piper")
        .arg("--help")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);

    if !piper_available {
        eprintln!("Skipping cold start latency benchmark: 'piper' executable not available");
        return;
    }

    let model_path = match std::env::var("HANDY_PIPER_SMOKE_MODEL") {
        Ok(path) => PathBuf::from(path),
        Err(_) => {
            eprintln!(
                "Skipping cold start latency benchmark: set HANDY_PIPER_SMOKE_MODEL to a valid .onnx model path"
            );
            return;
        }
    };

    if !model_path.exists() {
        eprintln!(
            "Skipping cold start latency benchmark: model file does not exist at {}",
            model_path.display()
        );
        return;
    }

    let config_path = sidecar_config_path(&model_path);
    if !config_path.exists() {
        eprintln!(
            "Skipping cold start latency benchmark: config file does not exist at {}",
            config_path.display()
        );
        return;
    }

    let wav_path = std::env::temp_dir().join(format!(
        "handy-tts-cold-{}.wav",
        chrono::Utc::now().timestamp_millis()
    ));

    let start = Instant::now();
    TtsManager::run_piper_cli_to_wav("Cold start benchmark", &model_path, &config_path, &wav_path)
        .expect("cold start piper run");
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_millis() <= 1500,
        "Cold start exceeded SC-001 threshold: {}ms",
        elapsed.as_millis()
    );

    fs::remove_file(&wav_path).expect("cleanup cold start wav");
}

#[test]
fn warm_start_latency_benchmark_meets_sc002_when_enabled() {
    if std::env::var("HANDY_PIPER_LATENCY_BENCH").ok().as_deref() != Some("1") {
        eprintln!("Skipping warm start latency benchmark: set HANDY_PIPER_LATENCY_BENCH=1");
        return;
    }

    let piper_available = Command::new("piper")
        .arg("--help")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);

    if !piper_available {
        eprintln!("Skipping warm start latency benchmark: 'piper' executable not available");
        return;
    }

    let model_path = match std::env::var("HANDY_PIPER_SMOKE_MODEL") {
        Ok(path) => PathBuf::from(path),
        Err(_) => {
            eprintln!(
                "Skipping warm start latency benchmark: set HANDY_PIPER_SMOKE_MODEL to a valid .onnx model path"
            );
            return;
        }
    };

    if !model_path.exists() {
        eprintln!(
            "Skipping warm start latency benchmark: model file does not exist at {}",
            model_path.display()
        );
        return;
    }

    let config_path = sidecar_config_path(&model_path);
    if !config_path.exists() {
        eprintln!(
            "Skipping warm start latency benchmark: config file does not exist at {}",
            config_path.display()
        );
        return;
    }

    let warmup_path = std::env::temp_dir().join(format!(
        "handy-tts-warmup-{}.wav",
        chrono::Utc::now().timestamp_millis()
    ));
    TtsManager::run_piper_cli_to_wav("Warmup", &model_path, &config_path, &warmup_path)
        .expect("warmup piper run");
    fs::remove_file(&warmup_path).expect("cleanup warmup wav");

    let measured_path = std::env::temp_dir().join(format!(
        "handy-tts-warm-{}.wav",
        chrono::Utc::now().timestamp_millis()
    ));
    let start = Instant::now();
    TtsManager::run_piper_cli_to_wav("Warm benchmark", &model_path, &config_path, &measured_path)
        .expect("warm benchmark piper run");
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_millis() <= 500,
        "Warm start exceeded SC-002 threshold: {}ms",
        elapsed.as_millis()
    );

    fs::remove_file(&measured_path).expect("cleanup warm benchmark wav");
}

#[test]
fn external_token_reuse_honors_expiry_safety_window() {
    let now = 1_700_000_000_000i64;

    let reusable = ExternalTokenCacheEntry {
        access_token: "cached".to_string(),
        expires_at_epoch_ms: now + 90_000,
    };
    let near_expiry = ExternalTokenCacheEntry {
        access_token: "stale".to_string(),
        expires_at_epoch_ms: now + 20_000,
    };

    assert!(TtsManager::is_token_reusable(&reusable, now));
    assert!(!TtsManager::is_token_reusable(&near_expiry, now));
}

#[test]
fn normalize_external_synthesis_payload_accepts_stream_audio() {
    let bytes = vec![0x52, 0x49, 0x46, 0x46];
    let normalized = TtsManager::normalize_external_synthesis_payload(Some("audio/wav"), &bytes)
        .expect("stream payload should normalize");

    match normalized {
        ExternalSynthesisResponse::StreamWav(payload) => assert_eq!(payload, bytes),
        ExternalSynthesisResponse::FileUrl(_) => panic!("expected stream payload"),
    }
}

#[test]
fn normalize_external_synthesis_payload_accepts_file_url_shape() {
    let body = br#"{\"file_url\":\"https://example.test/audio.wav\"}"#;
    let normalized = TtsManager::normalize_external_synthesis_payload(
        Some("application/json"),
        body,
    )
    .expect("file payload should normalize");

    match normalized {
        ExternalSynthesisResponse::FileUrl(url) => {
            assert_eq!(url, "https://example.test/audio.wav")
        }
        ExternalSynthesisResponse::StreamWav(_) => panic!("expected file-url payload"),
    }
}

#[test]
fn normalize_external_synthesis_payload_rejects_non_audio_non_file_payloads() {
    let body = br#"{\"status\":\"ok\"}"#;
    let result = TtsManager::normalize_external_synthesis_payload(Some("application/json"), body);
    assert!(result.is_err());
}

#[test]
fn provider_switch_marks_previous_request_as_canceled() {
    let request_id = "tts-request-7";

    assert!(!TtsManager::is_request_canceled(Some(request_id), request_id));
    assert!(TtsManager::is_request_canceled(None, request_id));
}

#[test]
fn replacing_active_request_cancels_stale_request() {
    let stale_request_id = "tts-request-4";
    let active_request_id = "tts-request-5";

    assert!(TtsManager::is_request_canceled(
        Some(active_request_id),
        stale_request_id
    ));
    assert!(!TtsManager::is_request_canceled(
        Some(active_request_id),
        active_request_id
    ));
}