use anyhow::{anyhow, Result};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use tauri::Manager;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;
use std::sync::Arc;
use crate::managers::key_service::KeyService;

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
    app_handle: Option<AppHandle>,
    db_path: PathBuf,
    key_service: Arc<KeyService>,
}

impl ReportVersionsManager {
    pub fn new(app_handle: &AppHandle, key_service: Arc<KeyService>) -> Self {
        let db_path = app_handle
            .path()
            .app_data_dir()
            .expect("Failed to resolve app data directory")
            .join("history.db");

        Self {
            app_handle: Some(app_handle.clone()),
            db_path,
            key_service,
        }
    }

    #[cfg(test)]
    pub fn new_for_tests(db_path: PathBuf) -> Self {
        Self {
            app_handle: None,
            db_path,
            key_service: Arc::new(KeyService::initialize().expect("Failed to initialize key service for tests")),
        }
    }

    fn get_connection(&self) -> Result<Connection> {
        Ok(crate::managers::key_service::open_encrypted_db(&self.db_path, &self.key_service)?)
    }

    fn now_unix_ms() -> i64 {
        Utc::now().timestamp_millis()
    }

    fn next_version_number_tx(tx: &Connection, history_entry_id: i64) -> Result<i64> {
        let current_max: i64 = tx.query_row(
            "SELECT COALESCE(MAX(version_number), 0) FROM report_versions WHERE history_entry_id = ?1",
            params![history_entry_id],
            |row| row.get(0),
        )?;
        Ok(current_max + 1)
    }

    fn ensure_history_entry_exists_tx(tx: &Connection, history_entry_id: i64) -> Result<()> {
        let exists: i64 = tx.query_row(
            "SELECT COUNT(1) FROM transcription_history WHERE id = ?1",
            params![history_entry_id],
            |row| row.get(0),
        )?;

        if exists == 0 {
            return Err(anyhow!("History entry not found"));
        }

        Ok(())
    }

    fn insert_version_tx(
        tx: &Connection,
        history_entry_id: i64,
        version_number: i64,
        status: ReportVersionStatus,
        source_type: ReportVersionSourceType,
        content: &str,
        manual_modified: bool,
        metadata_json: Option<&str>,
    ) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO report_versions (
                id,
                history_entry_id,
                version_number,
                status,
                source_type,
                created_at,
                content,
                manual_modified,
                metadata_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                history_entry_id,
                version_number,
                status.as_str(),
                source_type.as_str(),
                Self::now_unix_ms(),
                content,
                Self::bool_to_db(manual_modified),
                metadata_json,
            ],
        )?;

        Ok(id)
    }

    #[allow(dead_code)]
    pub fn bool_to_db(value: bool) -> i64 {
        if value {
            1
        } else {
            0
        }
    }

    #[allow(dead_code)]
    pub fn bool_from_db(value: i64) -> bool {
        value != 0
    }

    pub fn list_report_versions(&self, history_entry_id: i64) -> Result<Vec<ReportVersionSummary>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, history_entry_id, version_number, status, source_type, created_at, manual_modified
             FROM report_versions
             WHERE history_entry_id = ?1
             ORDER BY version_number DESC",
        )?;

        let rows = stmt.query_map(params![history_entry_id], |row| {
            let status_raw: String = row.get(3)?;
            let source_raw: String = row.get(4)?;
            let manual_modified_raw: i64 = row.get(6)?;

            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                status_raw,
                source_raw,
                row.get::<_, i64>(5)?,
                manual_modified_raw,
            ))
        })?;

        let mut versions = Vec::new();
        for row in rows {
            let (
                id,
                history_entry_id,
                version_number,
                status_raw,
                source_raw,
                created_at,
                manual_modified_raw,
            ) = row?;
            versions.push(ReportVersionSummary {
                id,
                history_entry_id,
                version_number,
                status: ReportVersionStatus::from_db(&status_raw)?,
                source_type: ReportVersionSourceType::from_db(&source_raw)?,
                created_at,
                manual_modified: Self::bool_from_db(manual_modified_raw),
            });
        }

        Ok(versions)
    }

    pub fn get_report_version(&self, version_id: &str) -> Result<Option<ReportVersion>> {
        let conn = self.get_connection()?;
        let row = conn
            .query_row(
                "SELECT id, history_entry_id, version_number, status, source_type, created_at, content, manual_modified, metadata_json
                 FROM report_versions
                 WHERE id = ?1",
                params![version_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, Option<String>>(8)?,
                    ))
                },
            )
            .optional()?;

        if let Some((
            id,
            history_entry_id,
            version_number,
            status_raw,
            source_raw,
            created_at,
            content,
            manual_modified_raw,
            metadata_json,
        )) = row
        {
            return Ok(Some(ReportVersion {
                id,
                history_entry_id,
                version_number,
                status: ReportVersionStatus::from_db(&status_raw)?,
                source_type: ReportVersionSourceType::from_db(&source_raw)?,
                created_at,
                content,
                manual_modified: Self::bool_from_db(manual_modified_raw),
                metadata_json,
            }));
        }

        Ok(None)
    }

    pub fn create_report_version_from_llm(
        &self,
        history_entry_id: i64,
        content: &str,
        source_type: ReportVersionSourceType,
        metadata_json: Option<&str>,
    ) -> Result<String> {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return Err(anyhow!("Report content cannot be empty"));
        }

        let mut conn = self.get_connection()?;
        let tx = conn.transaction()?;
        Self::ensure_history_entry_exists_tx(&tx, history_entry_id)?;
        let next_version_number = Self::next_version_number_tx(&tx, history_entry_id)?;

        let id = Self::insert_version_tx(
            &tx,
            history_entry_id,
            next_version_number,
            ReportVersionStatus::Draft,
            source_type,
            trimmed,
            false,
            metadata_json,
        )?;

        tx.commit()?;
        Ok(id)
    }

    pub fn create_report_version_from_manual(
        &self,
        history_entry_id: i64,
        content: &str,
        metadata_json: Option<&str>,
    ) -> Result<String> {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return Err(anyhow!("Report content cannot be empty"));
        }

        let mut conn = self.get_connection()?;
        let tx = conn.transaction()?;
        Self::ensure_history_entry_exists_tx(&tx, history_entry_id)?;
        let next_version_number = Self::next_version_number_tx(&tx, history_entry_id)?;

        let id = Self::insert_version_tx(
            &tx,
            history_entry_id,
            next_version_number,
            ReportVersionStatus::Draft,
            ReportVersionSourceType::Manual,
            trimmed,
            true,
            metadata_json,
        )?;

        tx.commit()?;
        Ok(id)
    }

    pub fn finalize_report_version(&self, version_id: &str) -> Result<String> {
        let mut conn = self.get_connection()?;
        let tx = conn.transaction()?;

        let source = tx
            .query_row(
                "SELECT history_entry_id, source_type, content, manual_modified, metadata_json
                 FROM report_versions
                 WHERE id = ?1",
                params![version_id],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, Option<String>>(4)?,
                    ))
                },
            )
            .optional()?;

        let Some((history_entry_id, source_type_raw, content, manual_modified_raw, metadata_json)) =
            source
        else {
            return Err(anyhow!("Report version not found"));
        };

        let next_version_number = Self::next_version_number_tx(&tx, history_entry_id)?;
        let source_type = ReportVersionSourceType::from_db(&source_type_raw)?;

        let id = Self::insert_version_tx(
            &tx,
            history_entry_id,
            next_version_number,
            ReportVersionStatus::Final,
            source_type,
            content.trim(),
            Self::bool_from_db(manual_modified_raw),
            metadata_json.as_deref(),
        )?;

        tx.commit()?;
        Ok(id)
    }

    pub fn submit_pass_on(
        &self,
        _history_entry_id: i64,
        _final_version_id: &str,
    ) -> Result<PassOnStatus> {
        Ok(PassOnStatus::Queued)
    }

    pub fn emit_report_versions_updated(&self, history_entry_id: i64) -> Result<()> {
        if let Some(app_handle) = &self.app_handle {
            app_handle
                .emit(
                    "report-versions-updated",
                    ReportVersionsUpdatedPayload { history_entry_id },
                )
                .map_err(|e| anyhow!("Failed to emit report-versions-updated: {}", e))?;
        }

        Ok(())
    }

    pub fn emit_pass_on_status_updated(
        &self,
        history_entry_id: i64,
        status: PassOnStatus,
        final_version_id: Option<String>,
    ) -> Result<()> {
        if let Some(app_handle) = &self.app_handle {
            app_handle
                .emit(
                    "pass-on-status-updated",
                    PassOnStatusUpdatedPayload {
                        history_entry_id,
                        status,
                        final_version_id,
                    },
                )
                .map_err(|e| anyhow!("Failed to emit pass-on-status-updated: {}", e))?;
        }

        Ok(())
    }
}
