use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ModelCategory {
    Stt,
    Llm,
    Tts,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CategoryLifecycleStatus {
    Queued,
    Downloading,
    Installing,
    Verifying,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BootPhase {
    Checking,
    Provisioning,
    Ready,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryState {
    pub category: ModelCategory,
    pub status: CategoryLifecycleStatus,
    pub progress_percent: Option<f64>,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BootStatus {
    pub requires_provisioning: bool,
    pub boot_phase: BootPhase,
    pub categories: Vec<CategoryState>,
    pub active_session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProvisioningState {
    pub session_id: String,
    pub boot_phase: BootPhase,
    pub categories: Vec<CategoryState>,
    pub can_retry: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StartProvisioningResponse {
    pub accepted: bool,
    pub session_id: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInstallRecord {
    pub category: ModelCategory,
    pub installed_model_id: String,
    pub installed_version: String,
    pub install_path: String,
    pub installed_at: String,
    pub verified_at: Option<String>,
    pub sha256_verified: bool,
    pub probe_verified: bool,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ManifestCategoryEntry {
    pub category: ModelCategory,
    pub model_id: String,
    pub version: String,
    pub url: String,
    pub sha256: Option<String>,
    pub bytes: Option<u64>,
    pub install_subdir: String,
    pub entrypoint: String,
    pub probe_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProvisioningManifest {
    pub manifest_version: String,
    pub updated_at: String,
    pub categories: Vec<ManifestCategoryEntry>,
}
