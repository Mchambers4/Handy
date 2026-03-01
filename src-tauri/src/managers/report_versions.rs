use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReportVersionStatus {
    Draft,
    Final,
}

#[allow(dead_code)]
impl ReportVersionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Final => "final",
        }
    }

    pub fn from_db(value: &str) -> Result<Self> {
        match value {
            "draft" => Ok(Self::Draft),
            "final" => Ok(Self::Final),
            _ => Err(anyhow!("Unknown report version status: {}", value)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReportVersionSourceType {
    Llm,
    Manual,
    Hybrid,
}

#[allow(dead_code)]
impl ReportVersionSourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Llm => "llm",
            Self::Manual => "manual",
            Self::Hybrid => "hybrid",
        }
    }

    pub fn from_db(value: &str) -> Result<Self> {
        match value {
            "llm" => Ok(Self::Llm),
            "manual" => Ok(Self::Manual),
            "hybrid" => Ok(Self::Hybrid),
            _ => Err(anyhow!("Unknown report source type: {}", value)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct ReportVersionSummary {
    pub id: String,
    pub history_entry_id: i64,
    pub version_number: i64,
    pub status: ReportVersionStatus,
    pub source_type: ReportVersionSourceType,
    pub created_at: i64,
    pub manual_modified: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct ReportVersion {
    pub id: String,
    pub history_entry_id: i64,
    pub version_number: i64,
    pub status: ReportVersionStatus,
    pub source_type: ReportVersionSourceType,
    pub created_at: i64,
    pub content: String,
    pub manual_modified: bool,
    pub metadata_json: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PassOnStatus {
    Queued,
    Failed,
    Cancelled,
    Sent,
}

#[allow(dead_code)]
impl PassOnStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Sent => "sent",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct ReportVersionsUpdatedPayload {
    pub history_entry_id: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct PassOnStatusUpdatedPayload {
    pub history_entry_id: i64,
    pub status: PassOnStatus,
    pub final_version_id: Option<String>,
}

pub struct ReportVersionsManager {
    app_handle: AppHandle,
}

impl ReportVersionsManager {
    pub fn new(app_handle: &AppHandle) -> Self {
        Self {
            app_handle: app_handle.clone(),
        }
    }

    #[allow(dead_code)]
    pub fn bool_to_db(value: bool) -> i64 {
        if value { 1 } else { 0 }
    }

    #[allow(dead_code)]
    pub fn bool_from_db(value: i64) -> bool {
        value != 0
    }

    pub fn list_report_versions(&self, _history_entry_id: i64) -> Result<Vec<ReportVersionSummary>> {
        Ok(Vec::new())
    }

    pub fn get_report_version(&self, _version_id: &str) -> Result<Option<ReportVersion>> {
        Ok(None)
    }

    pub fn create_report_version_from_llm(
        &self,
        _history_entry_id: i64,
        _content: &str,
        _source_type: ReportVersionSourceType,
        _metadata_json: Option<&str>,
    ) -> Result<String> {
        Err(anyhow!("create_report_version_from_llm not implemented"))
    }

    pub fn create_report_version_from_manual(
        &self,
        _history_entry_id: i64,
        _content: &str,
        _metadata_json: Option<&str>,
    ) -> Result<String> {
        Err(anyhow!("create_report_version_from_manual not implemented"))
    }

    pub fn finalize_report_version(&self, _version_id: &str) -> Result<String> {
        Err(anyhow!("finalize_report_version not implemented"))
    }

    pub fn submit_pass_on(&self, _history_entry_id: i64, _final_version_id: &str) -> Result<PassOnStatus> {
        Ok(PassOnStatus::Queued)
    }

    pub fn emit_report_versions_updated(&self, history_entry_id: i64) -> Result<()> {
        self.app_handle
            .emit(
                "report-versions-updated",
                ReportVersionsUpdatedPayload { history_entry_id },
            )
            .map_err(|e| anyhow!("Failed to emit report-versions-updated: {}", e))
    }

    pub fn emit_pass_on_status_updated(
        &self,
        history_entry_id: i64,
        status: PassOnStatus,
        final_version_id: Option<String>,
    ) -> Result<()> {
        self.app_handle
            .emit(
                "pass-on-status-updated",
                PassOnStatusUpdatedPayload {
                    history_entry_id,
                    status,
                    final_version_id,
                },
            )
            .map_err(|e| anyhow!("Failed to emit pass-on-status-updated: {}", e))
    }
}
