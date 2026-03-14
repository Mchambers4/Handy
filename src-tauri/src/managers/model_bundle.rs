use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::json;
use specta::Type;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};
use tauri::AppHandle;
use tauri::{Emitter, Manager};
use uuid::Uuid;
use zip::ZipArchive;

const DEFAULT_PACKAGE_FILENAME: &str = "models.zip";
const MODEL_BUNDLE_METADATA_URL_ENV: &str = "BP_MODELS_METADATA_URL";
const MODEL_BUNDLE_METADATA_URL_COMPILETIME: Option<&str> = option_env!("BP_MODELS_METADATA_URL");
const DEFAULT_RETRY_BUDGET_PER_PHASE: u8 = 3;
const INSTALL_PATH_HINTS: [(&str, &str, &str); 3] = [
    ("stt", "models", "parakeet-tdt-0.6b-v3-int8"),
    ("llm", "llm_models", "Llama-3.2-3B-Instruct.Q5_K_M.gguf"),
    ("tts", "tts_models", "model.onnx"),
];
const REQUIRED_STT_BUNDLE_ENTRIES: [(&str, &str, &str); 1] =
    [("stt", "models", "parakeet-tdt-0.6b-v3-int8")];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelBundleInstallPhase {
    Idle,
    RequestingUrl,
    Downloading,
    Extracting,
    Validating,
    Success,
    Error,
}

impl ModelBundleInstallPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::RequestingUrl => "requesting_url",
            Self::Downloading => "downloading",
            Self::Extracting => "extracting",
            Self::Validating => "validating",
            Self::Success => "success",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallModelBundleRequest {
    pub api_key: String,
    pub version: String,
    pub package_filename: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InstalledFolders {
    pub models: String,
    pub tts_models: String,
    pub llm_models: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelBundleInstallAttempt {
    pub correlation_id: String,
    pub requested_version_hint: Option<String>,
    pub resolved_version: Option<String>,
    pub state: ModelBundleInstallPhase,
    pub phase_retry_counts: HashMap<String, u8>,
    pub retry_budget_per_phase: u8,
}

#[allow(dead_code)]
impl ModelBundleInstallAttempt {
    #[allow(dead_code)]
    pub fn new(correlation_id: String, requested_version_hint: Option<String>) -> Self {
        let mut phase_retry_counts = HashMap::new();
        phase_retry_counts.insert("downloading".to_string(), 0);
        phase_retry_counts.insert("extracting".to_string(), 0);
        phase_retry_counts.insert("validating".to_string(), 0);

        Self {
            correlation_id,
            requested_version_hint,
            resolved_version: None,
            state: ModelBundleInstallPhase::Idle,
            phase_retry_counts,
            retry_budget_per_phase: DEFAULT_RETRY_BUDGET_PER_PHASE,
        }
    }

    #[allow(dead_code)]
    pub fn retry_count_for_phase(&self, phase: ModelBundleInstallPhase) -> u8 {
        self.phase_retry_counts
            .get(phase.as_str())
            .copied()
            .unwrap_or_default()
    }

    #[allow(dead_code)]
    pub fn can_retry_phase(&self, phase: ModelBundleInstallPhase) -> bool {
        self.retry_count_for_phase(phase) < self.retry_budget_per_phase
    }

    #[allow(dead_code)]
    pub fn increment_retry_for_phase(&mut self, phase: ModelBundleInstallPhase) {
        let key = phase.as_str().to_string();
        let current = self
            .phase_retry_counts
            .get(&key)
            .copied()
            .unwrap_or_default();
        self.phase_retry_counts
            .insert(key, current.saturating_add(1));
    }

    #[allow(dead_code)]
    pub fn reset_for_redownload(&mut self) {
        self.state = ModelBundleInstallPhase::RequestingUrl;
        self.phase_retry_counts.insert("downloading".to_string(), 0);
        self.phase_retry_counts.insert("extracting".to_string(), 0);
        self.phase_retry_counts.insert("validating".to_string(), 0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelBundleProgressPayload {
    pub correlation_id: String,
    pub phase: String,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub percent: Option<f64>,
    pub speed_bps: Option<f64>,
    pub eta_seconds: Option<f64>,
    pub current_file: Option<String>,
    pub extracted_count: Option<u64>,
    pub total_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelBundleStartedPayload {
    pub correlation_id: String,
    pub phase: String,
    pub requested_version_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelBundleErrorPayload {
    pub correlation_id: String,
    pub phase: String,
    pub error_code: String,
    pub message: String,
    pub retryable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallModelBundleResponse {
    pub correlation_id: String,
    pub version: String,
    pub app_data_dir: String,
    pub folders: InstalledFolders,
    pub cleanup_deleted: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelBundleMetadata {
    pub version: String,
    pub package: ModelBundlePackage,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelBundlePackage {
    pub url: String,
    pub filename: Option<String>,
}

pub struct ModelBundleManager {
    app_handle: AppHandle,
}

#[allow(dead_code)]
impl ModelBundleManager {
    pub fn new(app_handle: &AppHandle) -> Self {
        Self {
            app_handle: app_handle.clone(),
        }
    }

    pub fn new_correlation_id(&self) -> String {
        Uuid::new_v4().to_string()
    }

    pub fn new_install_attempt(
        &self,
        requested_version_hint: Option<String>,
    ) -> ModelBundleInstallAttempt {
        ModelBundleInstallAttempt::new(self.new_correlation_id(), requested_version_hint)
    }

    #[allow(dead_code)]
    pub fn classify_error(
        phase: ModelBundleInstallPhase,
        message: &str,
    ) -> ModelBundleErrorPayload {
        let lowered = message.to_ascii_lowercase();

        let (error_code, retryable) = match phase {
            ModelBundleInstallPhase::RequestingUrl => {
                if lowered.contains("invalid")
                    || lowered.contains("expired")
                    || lowered.contains("unauthorized")
                {
                    ("auth_invalid_key", false)
                } else {
                    ("metadata_request_failed", true)
                }
            }
            ModelBundleInstallPhase::Downloading => {
                if lowered.contains("network") || lowered.contains("timeout") {
                    ("download_network_failure", true)
                } else {
                    ("download_failed", true)
                }
            }
            ModelBundleInstallPhase::Extracting => {
                if lowered.contains("unsafe archive")
                    || lowered.contains("corrupt")
                    || lowered.contains("invalid")
                {
                    ("extract_invalid_archive", true)
                } else {
                    ("extract_failed", true)
                }
            }
            ModelBundleInstallPhase::Validating => {
                if lowered.contains("missing required folder") {
                    ("validation_missing_folder", false)
                } else {
                    ("validation_failed", false)
                }
            }
            _ => ("model_bundle_install_failed", false),
        };

        ModelBundleErrorPayload {
            correlation_id: String::new(),
            phase: phase.as_str().to_string(),
            error_code: error_code.to_string(),
            message: message.to_string(),
            retryable,
        }
    }

    #[allow(dead_code)]
    pub fn classify_error_with_attempt(
        attempt: &ModelBundleInstallAttempt,
        phase: ModelBundleInstallPhase,
        message: &str,
    ) -> ModelBundleErrorPayload {
        let mut classified = Self::classify_error(phase, message);
        classified.correlation_id = attempt.correlation_id.clone();

        if !attempt.can_retry_phase(phase) {
            classified.retryable = false;
        }

        classified
    }

    fn emit_classified_error(
        &self,
        attempt: &ModelBundleInstallAttempt,
        phase: ModelBundleInstallPhase,
        message: &str,
    ) {
        let payload = Self::classify_error_with_attempt(attempt, phase, message);
        let _ = self.app_handle.emit("model-bundle-error", payload);
    }

    pub fn build_download_progress(
        &self,
        correlation_id: &str,
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    ) -> ModelBundleProgressPayload {
        let percent = total_bytes.and_then(|total| {
            if total > 0 {
                Some((downloaded_bytes as f64 / total as f64) * 100.0)
            } else {
                None
            }
        });

        ModelBundleProgressPayload {
            correlation_id: correlation_id.to_string(),
            phase: "download".to_string(),
            downloaded_bytes: Some(downloaded_bytes),
            total_bytes,
            percent,
            speed_bps: None,
            eta_seconds: None,
            current_file: None,
            extracted_count: None,
            total_count: None,
        }
    }

    pub async fn install_model_bundle(
        &self,
        request: InstallModelBundleRequest,
    ) -> Result<InstallModelBundleResponse> {
        let mut attempt = self.new_install_attempt(Some(request.version.clone()));
        attempt.state = ModelBundleInstallPhase::RequestingUrl;
        let _ = self.app_handle.emit(
            "model-bundle-started",
            ModelBundleStartedPayload {
                correlation_id: attempt.correlation_id.clone(),
                phase: ModelBundleInstallPhase::RequestingUrl.as_str().to_string(),
                requested_version_hint: Some(request.version.clone()),
            },
        );
        log::info!(
            "model_bundle install phase=requesting_url correlation_id={} requested_version_hint={}",
            attempt.correlation_id,
            request.version
        );

        let app_data_dir = self
            .app_handle
            .path()
            .app_data_dir()
            .map_err(|e| anyhow!("Failed to get app data directory: {e}"))?;

        if Self::is_model_bundle_installed(&app_data_dir) {
            let folders = Self::validate_installed_folders(&app_data_dir)?;
            let _ = Self::refresh_installed_registry_install_paths(&app_data_dir);
            let response = InstallModelBundleResponse {
                correlation_id: attempt.correlation_id.clone(),
                version: request.version.clone(),
                app_data_dir: app_data_dir.to_string_lossy().to_string(),
                folders: folders.clone(),
                cleanup_deleted: None,
            };

            log::info!(
                "model_bundle install skipped (already installed) correlation_id={} version={}",
                response.correlation_id,
                response.version
            );

            let _ = self.app_handle.emit(
                "model-bundle-installed",
                json!({
                    "correlationId": response.correlation_id,
                    "version": response.version,
                    "appDataDir": response.app_data_dir,
                    "folders": {
                        "models": folders.models,
                        "tts_models": folders.tts_models,
                        "llm_models": folders.llm_models
                    }
                }),
            );

            return Ok(response);
        }

        let downloads_dir = app_data_dir.join("downloads");
        fs::create_dir_all(&downloads_dir)?;

        let seeded_zip_path = downloads_dir.join(DEFAULT_PACKAGE_FILENAME);
        if seeded_zip_path.exists() {
            log::info!(
                "model_bundle install seeded archive detected correlation_id={} archive={}",
                attempt.correlation_id,
                seeded_zip_path.to_string_lossy()
            );

            attempt.state = ModelBundleInstallPhase::Extracting;
            if let Err(error) = Self::extract_bundle_zip(
                &seeded_zip_path,
                &app_data_dir,
                Some(&self.app_handle),
                Some(&attempt.correlation_id),
            ) {
                log::warn!(
                    "model_bundle seeded archive extraction failed correlation_id={} error={} (falling back to remote download)",
                    attempt.correlation_id,
                    error
                );
                let _ = fs::remove_file(&seeded_zip_path);
            } else {
                attempt.state = ModelBundleInstallPhase::Validating;
                match Self::validate_installed_folders(&app_data_dir) {
                    Ok(folders) => {
                        let cleanup_deleted = match fs::remove_file(&seeded_zip_path) {
                            Ok(()) => Some(true),
                            Err(error) => {
                                log::warn!("Model bundle cleanup failed: {error}");
                                let cleanup_error = ModelBundleErrorPayload {
                                    correlation_id: attempt.correlation_id.clone(),
                                    phase: "cleanup".to_string(),
                                    error_code: "cleanup_delete_failed".to_string(),
                                    message: error.to_string(),
                                    retryable: false,
                                };
                                let _ = self.app_handle.emit("model-bundle-error", cleanup_error);
                                Some(false)
                            }
                        };

                        let response = InstallModelBundleResponse {
                            correlation_id: attempt.correlation_id.clone(),
                            version: request.version.clone(),
                            app_data_dir: app_data_dir.to_string_lossy().to_string(),
                            folders: folders.clone(),
                            cleanup_deleted,
                        };

                        log::info!(
                            "model_bundle install phase=success correlation_id={} version={} source=seeded_archive cleanup_deleted={}",
                            response.correlation_id,
                            response.version,
                            response.cleanup_deleted.unwrap_or(false)
                        );

                        let _ = self.app_handle.emit(
                            "model-bundle-installed",
                            json!({
                                "correlationId": response.correlation_id,
                                "version": response.version,
                                "appDataDir": response.app_data_dir,
                                "folders": {
                                    "models": folders.models,
                                    "tts_models": folders.tts_models,
                                    "llm_models": folders.llm_models
                                }
                            }),
                        );

                        return Ok(response);
                    }
                    Err(error) => {
                        log::warn!(
                            "model_bundle seeded archive validation failed correlation_id={} error={} (falling back to remote download)",
                            attempt.correlation_id,
                            error
                        );
                    }
                }
            }

            attempt.state = ModelBundleInstallPhase::RequestingUrl;
        }

        let metadata_url = std::env::var(MODEL_BUNDLE_METADATA_URL_ENV)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .or_else(|| {
                MODEL_BUNDLE_METADATA_URL_COMPILETIME
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string)
            })
            .ok_or_else(|| anyhow!("{} is not configured", MODEL_BUNDLE_METADATA_URL_ENV))?;

        let client = reqwest::Client::new();
        let metadata = match Self::fetch_metadata_from_endpoint(
            &client,
            &metadata_url,
            &request.api_key,
            Some(request.version.as_str()),
            request.package_filename.as_deref(),
        )
        .await
        {
            Ok(metadata) => metadata,
            Err(error) => {
                attempt.increment_retry_for_phase(ModelBundleInstallPhase::RequestingUrl);
                self.emit_classified_error(
                    &attempt,
                    ModelBundleInstallPhase::RequestingUrl,
                    &error.to_string(),
                );
                return Err(error);
            }
        };
        attempt.resolved_version = Some(metadata.version.clone());

        let package_filename = request
            .package_filename
            .or(metadata.package.filename.clone())
            .unwrap_or_else(|| DEFAULT_PACKAGE_FILENAME.to_string());
        let zip_path = downloads_dir.join(package_filename);

        attempt.state = ModelBundleInstallPhase::Downloading;
        log::info!(
            "model_bundle install phase=downloading correlation_id={} resolved_version={}",
            attempt.correlation_id,
            metadata.version
        );
        if let Err(error) = self
            .download_bundle(
                &client,
                &metadata.package.url,
                &zip_path,
                &attempt.correlation_id,
            )
            .await
        {
            let _ = fs::remove_file(&zip_path);
            attempt.increment_retry_for_phase(ModelBundleInstallPhase::Downloading);
            attempt.reset_for_redownload();
            self.emit_classified_error(
                &attempt,
                ModelBundleInstallPhase::Downloading,
                &error.to_string(),
            );
            return Err(error);
        }

        attempt.state = ModelBundleInstallPhase::Extracting;
        log::info!(
            "model_bundle install phase=extracting correlation_id={} archive={}",
            attempt.correlation_id,
            zip_path.to_string_lossy()
        );
        if let Err(error) = Self::extract_bundle_zip(
            &zip_path,
            &app_data_dir,
            Some(&self.app_handle),
            Some(&attempt.correlation_id),
        ) {
            attempt.increment_retry_for_phase(ModelBundleInstallPhase::Extracting);
            self.emit_classified_error(
                &attempt,
                ModelBundleInstallPhase::Extracting,
                &error.to_string(),
            );
            return Err(error);
        }

        attempt.state = ModelBundleInstallPhase::Validating;
        log::info!(
            "model_bundle install phase=validating correlation_id={}",
            attempt.correlation_id
        );
        let folders = match Self::validate_installed_folders(&app_data_dir) {
            Ok(folders) => folders,
            Err(error) => {
                attempt.increment_retry_for_phase(ModelBundleInstallPhase::Validating);
                self.emit_classified_error(
                    &attempt,
                    ModelBundleInstallPhase::Validating,
                    &error.to_string(),
                );
                return Err(error);
            }
        };

        let cleanup_deleted = match fs::remove_file(&zip_path) {
            Ok(()) => Some(true),
            Err(error) => {
                log::warn!("Model bundle cleanup failed: {error}");
                let cleanup_error = ModelBundleErrorPayload {
                    correlation_id: attempt.correlation_id.clone(),
                    phase: "cleanup".to_string(),
                    error_code: "cleanup_delete_failed".to_string(),
                    message: error.to_string(),
                    retryable: false,
                };
                let _ = self.app_handle.emit("model-bundle-error", cleanup_error);
                Some(false)
            }
        };

        let response = InstallModelBundleResponse {
            correlation_id: attempt.correlation_id.clone(),
            version: metadata.version,
            app_data_dir: app_data_dir.to_string_lossy().to_string(),
            folders: folders.clone(),
            cleanup_deleted,
        };
        log::info!(
            "model_bundle install phase=success correlation_id={} version={} cleanup_deleted={}",
            response.correlation_id,
            response.version,
            response.cleanup_deleted.unwrap_or(false)
        );

        let _ = self.app_handle.emit(
            "model-bundle-installed",
            json!({
                "correlationId": response.correlation_id,
                "version": response.version,
                "appDataDir": response.app_data_dir,
                "folders": {
                    "models": folders.models,
                    "tts_models": folders.tts_models,
                    "llm_models": folders.llm_models
                }
            }),
        );

        Ok(response)
    }

    pub async fn fetch_metadata_from_endpoint(
        client: &reqwest::Client,
        endpoint: &str,
        api_key: &str,
        version_hint: Option<&str>,
        package_hint: Option<&str>,
    ) -> Result<ModelBundleMetadata> {
        let mut request_builder = client
            .get(endpoint)
            .header("x-api-key", api_key)
            .header("authorization", format!("Bearer {api_key}"));

        if let Some(version) = version_hint
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            request_builder = request_builder.query(&[("version", version)]);
        }

        if let Some(package) = package_hint
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            request_builder = request_builder.query(&[("package", package)]);
        }

        let response = request_builder.send().await?;

        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(anyhow!("Key invalid or expired"));
        }

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| String::from("<unreadable response body>"));
            return Err(anyhow!(
                "Metadata request failed with status {}: {}",
                status,
                body
            ));
        }

        let metadata: ModelBundleMetadata = response.json().await?;
        if metadata.package.url.trim().is_empty() {
            return Err(anyhow!("Package URL missing from metadata response"));
        }
        if metadata.version.trim().is_empty() {
            return Err(anyhow!("Package version missing from metadata response"));
        }

        Ok(metadata)
    }

    pub async fn download_bundle(
        &self,
        client: &reqwest::Client,
        url: &str,
        destination: &Path,
        correlation_id: &str,
    ) -> Result<()> {
        let response = match client.get(url).send().await {
            Ok(response) => response,
            Err(error) => {
                let _ = fs::remove_file(destination);
                return Err(error.into());
            }
        };
        if !response.status().is_success() {
            let _ = fs::remove_file(destination);
            return Err(anyhow!("Download failed with status {}", response.status()));
        }

        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }

        let total_bytes = response.content_length();
        let mut downloaded_bytes: u64 = 0;
        let mut file = File::create(destination)?;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = match chunk {
                Ok(bytes) => bytes,
                Err(error) => {
                    let _ = fs::remove_file(destination);
                    return Err(error.into());
                }
            };

            if let Err(error) = file.write_all(&chunk) {
                let _ = fs::remove_file(destination);
                return Err(error.into());
            }
            downloaded_bytes += chunk.len() as u64;

            let payload =
                self.build_download_progress(correlation_id, downloaded_bytes, total_bytes);
            let _ = self.app_handle.emit("download-progress", payload);
        }

        Ok(())
    }

    pub fn resolve_archive_entry_path(base_dir: &Path, entry_name: &str) -> Result<PathBuf> {
        let entry_path = Path::new(entry_name);
        for component in entry_path.components() {
            match component {
                Component::Prefix(_) | Component::RootDir | Component::ParentDir => {
                    return Err(anyhow!("Unsafe archive entry path: {entry_name}"));
                }
                _ => {}
            }
        }

        Ok(base_dir.join(entry_path))
    }

    pub fn extract_bundle_zip(
        zip_path: &Path,
        app_data_dir: &Path,
        app_handle: Option<&AppHandle>,
        correlation_id: Option<&str>,
    ) -> Result<()> {
        let zip_file = File::open(zip_path)?;
        let mut archive = ZipArchive::new(zip_file)?;
        let mut total_file_entries: u64 = 0;
        let mut total_extract_bytes: u64 = 0;
        for index in 0..archive.len() {
            let entry = archive.by_index(index)?;
            if entry.is_dir() {
                continue;
            }
            total_file_entries = total_file_entries.saturating_add(1);
            total_extract_bytes = total_extract_bytes.saturating_add(entry.size());
        }

        let mut extracted_count: u64 = 0;
        let mut extracted_bytes: u64 = 0;
        let mut last_emit = Instant::now();
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;
            let entry_name = entry.name().to_string();
            let destination = Self::resolve_archive_entry_path(app_data_dir, &entry_name)?;

            if entry.is_dir() {
                fs::create_dir_all(&destination)?;
                continue;
            }

            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }

            let mut out_file = File::create(&destination)?;
            let mut buffer = [0u8; 1024 * 1024];
            loop {
                let bytes_read = entry.read(&mut buffer)?;
                if bytes_read == 0 {
                    break;
                }
                out_file.write_all(&buffer[..bytes_read])?;
                extracted_bytes = extracted_bytes.saturating_add(bytes_read as u64);

                if let (Some(app), Some(correlation)) = (app_handle, correlation_id) {
                    if last_emit.elapsed() >= Duration::from_millis(125) {
                        let percent = if total_extract_bytes > 0 {
                            Some((extracted_bytes as f64 / total_extract_bytes as f64) * 100.0)
                        } else if total_file_entries > 0 {
                            Some((extracted_count as f64 / total_file_entries as f64) * 100.0)
                        } else {
                            None
                        };
                        let payload = ModelBundleProgressPayload {
                            correlation_id: correlation.to_string(),
                            phase: "extract".to_string(),
                            downloaded_bytes: None,
                            total_bytes: None,
                            percent,
                            speed_bps: None,
                            eta_seconds: None,
                            current_file: Some(entry_name.clone()),
                            extracted_count: Some(extracted_count),
                            total_count: Some(total_file_entries),
                        };
                        let _ = app.emit("download-progress", payload);
                        last_emit = Instant::now();
                    }
                }
            }
            extracted_count += 1;

            if let (Some(app), Some(correlation)) = (app_handle, correlation_id) {
                let payload = ModelBundleProgressPayload {
                    correlation_id: correlation.to_string(),
                    phase: "extract".to_string(),
                    downloaded_bytes: None,
                    total_bytes: None,
                    percent: if total_extract_bytes > 0 {
                        Some((extracted_bytes as f64 / total_extract_bytes as f64) * 100.0)
                    } else if total_file_entries > 0 {
                        Some((extracted_count as f64 / total_file_entries as f64) * 100.0)
                    } else {
                        None
                    },
                    speed_bps: None,
                    eta_seconds: None,
                    current_file: Some(entry_name),
                    extracted_count: Some(extracted_count),
                    total_count: Some(total_file_entries),
                };
                let _ = app.emit("download-progress", payload);
                last_emit = Instant::now();
            }
        }

        Self::refresh_installed_registry_install_paths(app_data_dir)?;

        Ok(())
    }

    fn refresh_installed_registry_install_paths(app_data_dir: &Path) -> Result<()> {
        let registry_path = app_data_dir.join("models").join("installed.json");
        if !registry_path.exists() {
            return Ok(());
        }

        let raw = fs::read_to_string(&registry_path)?;
        let mut registry_value: serde_json::Value =
            serde_json::from_str(&raw).map_err(|error| {
                anyhow!(
                    "Failed to parse installed registry {}: {}",
                    registry_path.display(),
                    error
                )
            })?;

        let records = registry_value
            .get_mut("records")
            .and_then(|records| records.as_object_mut())
            .ok_or_else(|| {
                anyhow!(
                    "Installed registry {} is missing a records object",
                    registry_path.display()
                )
            })?;

        for (category_key, install_subdir, entrypoint) in INSTALL_PATH_HINTS {
            let Some(record) = records
                .get_mut(category_key)
                .and_then(|record| record.as_object_mut())
            else {
                continue;
            };

            let install_path = app_data_dir
                .join(install_subdir)
                .join(entrypoint)
                .to_string_lossy()
                .to_string();
            record.insert(
                "installPath".to_string(),
                serde_json::Value::String(install_path),
            );
        }

        let updated_registry = serde_json::to_string_pretty(&registry_value)?;
        fs::write(&registry_path, updated_registry)?;

        Ok(())
    }

    pub fn is_model_bundle_installed(app_data_dir: &Path) -> bool {
        if Self::validate_installed_folders(app_data_dir).is_err() {
            return false;
        }

        for (_, install_subdir, entrypoint) in REQUIRED_STT_BUNDLE_ENTRIES {
            if !app_data_dir.join(install_subdir).join(entrypoint).exists() {
                return false;
            }
        }

        true
    }

    pub fn validate_installed_folders(app_data_dir: &Path) -> Result<InstalledFolders> {
        let models_dir = app_data_dir.join("models");
        let tts_models_dir = app_data_dir.join("tts_models");
        let llm_models_dir = app_data_dir.join("llm_models");

        if !models_dir.is_dir() {
            return Err(anyhow!(
                "Missing required folder: {}",
                models_dir.to_string_lossy()
            ));
        }

        if !Self::directory_contains_file(&models_dir)? {
            return Err(anyhow!(
                "Required folder is empty: {}",
                models_dir.to_string_lossy()
            ));
        }

        Ok(InstalledFolders {
            models: models_dir.to_string_lossy().to_string(),
            tts_models: tts_models_dir.to_string_lossy().to_string(),
            llm_models: llm_models_dir.to_string_lossy().to_string(),
        })
    }

    fn directory_contains_file(dir: &Path) -> Result<bool> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                return Ok(true);
            }
            if path.is_dir() && Self::directory_contains_file(&path)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
