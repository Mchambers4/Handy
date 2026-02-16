use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEventInput, TelemetryOutcome, TelemetryStage,
};
use anyhow::Result;
use chrono::{TimeZone, Utc};
use log::{debug, error, info};
use rusqlite::{params, Connection, OptionalExtension};
use rusqlite_migration::{Migrations, M};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

static MIGRATIONS: &[M] = &[
    M::up(
        "CREATE TABLE IF NOT EXISTS notes (
        id TEXT PRIMARY KEY,
        title TEXT,
        body TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    );",
    ),
    M::up("ALTER TABLE notes ADD COLUMN sync_status TEXT NOT NULL DEFAULT 'pending';"),
    M::up("ALTER TABLE notes ADD COLUMN sync_attempts INTEGER NOT NULL DEFAULT 0;"),
    M::up("ALTER TABLE notes ADD COLUMN last_sync_at INTEGER;"),
    M::up("ALTER TABLE notes ADD COLUMN last_sync_error TEXT;"),
];

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct Note {
    pub id: String,
    pub title: Option<String>,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub sync_status: String,
    pub sync_attempts: i64,
    pub last_sync_at: Option<String>,
    pub last_sync_error: Option<String>,
}

pub struct NotesManager {
    app_handle: AppHandle,
    db_path: PathBuf,
}

impl NotesManager {
    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        let app_data_dir = app_handle.path().app_data_dir()?;
        let db_path = app_data_dir.join("notes.db");

        let manager = Self {
            app_handle: app_handle.clone(),
            db_path,
        };

        manager.init_database()?;

        Ok(manager)
    }

    fn init_database(&self) -> Result<()> {
        info!("Initializing notes database at {:?}", self.db_path);
        let mut conn = Connection::open(&self.db_path)?;

        let migrations = Migrations::new(MIGRATIONS.to_vec());

        #[cfg(debug_assertions)]
        migrations.validate().expect("Invalid notes migrations");

        let version_before: i32 =
            conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

        migrations.to_latest(&mut conn)?;

        let version_after: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

        if version_after > version_before {
            info!(
                "Notes database migrated from version {} to {}",
                version_before, version_after
            );
        }

        Ok(())
    }

    fn get_connection(&self) -> Result<Connection> {
        Ok(Connection::open(&self.db_path)?)
    }

    fn timestamp_to_string(timestamp: i64) -> String {
        Utc.timestamp_opt(timestamp, 0)
            .single()
            .unwrap_or_else(Utc::now)
            .to_rfc3339()
    }

    fn row_to_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
        let created_at: i64 = row.get("created_at")?;
        let updated_at: i64 = row.get("updated_at")?;
        let deleted_at: Option<i64> = row.get("deleted_at")?;
        let last_sync_at: Option<i64> = row.get("last_sync_at")?;

        Ok(Note {
            id: row.get("id")?,
            title: row.get("title")?,
            body: row.get("body")?,
            created_at: Self::timestamp_to_string(created_at),
            updated_at: Self::timestamp_to_string(updated_at),
            deleted_at: deleted_at.map(Self::timestamp_to_string),
            sync_status: row.get("sync_status")?,
            sync_attempts: row.get("sync_attempts")?,
            last_sync_at: last_sync_at.map(Self::timestamp_to_string),
            last_sync_error: row.get("last_sync_error")?,
        })
    }

    pub async fn create_note(&self, body: String, title: Option<String>) -> Result<Note> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        let note_id = Uuid::new_v4().to_string();

        conn.execute(
            "INSERT INTO notes (id, title, body, created_at, updated_at, sync_status, sync_attempts) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![note_id, title, body, now, now, "pending", 0],
        )?;

        let note = Note {
            id: note_id,
            title,
            body,
            created_at: Self::timestamp_to_string(now),
            updated_at: Self::timestamp_to_string(now),
            deleted_at: None,
            sync_status: "pending".to_string(),
            sync_attempts: 0,
            last_sync_at: None,
            last_sync_error: None,
        };

        if let Err(e) = self.app_handle.emit("notes-updated", ()) {
            error!("Failed to emit notes-updated event: {}", e);
        }

        Ok(note)
    }

    pub async fn list_notes(&self) -> Result<Vec<Note>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, body, created_at, updated_at, deleted_at, sync_status, sync_attempts, last_sync_at, last_sync_error FROM notes WHERE deleted_at IS NULL ORDER BY updated_at DESC",
        )?;

        let rows = stmt.query_map([], Self::row_to_note)?;
        let mut notes = Vec::new();
        for row in rows {
            notes.push(row?);
        }

        Ok(notes)
    }

    pub async fn get_note(&self, id: String) -> Result<Option<Note>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, body, created_at, updated_at, deleted_at, sync_status, sync_attempts, last_sync_at, last_sync_error FROM notes WHERE id = ?1",
        )?;

        let note = stmt.query_row([id], Self::row_to_note).optional()?;
        Ok(note)
    }

    pub async fn update_note(
        &self,
        id: String,
        body: String,
        title: Option<String>,
    ) -> Result<Option<Note>> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();

        let updated = conn.execute(
            "UPDATE notes SET title = ?1, body = ?2, updated_at = ?3, sync_status = 'pending', sync_attempts = 0, last_sync_at = NULL, last_sync_error = NULL WHERE id = ?4 AND deleted_at IS NULL",
            params![title, body, now, id],
        )?;

        if updated == 0 {
            return Ok(None);
        }

        let note = self.get_note(id).await?;

        if let Err(e) = self.app_handle.emit("notes-updated", ()) {
            error!("Failed to emit notes-updated event: {}", e);
        }

        Ok(note)
    }

    pub async fn delete_note(&self, id: String) -> Result<bool> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();

        let updated = conn.execute(
            "UPDATE notes SET deleted_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
            params![now, id],
        )?;

        if updated > 0 {
            debug!("Soft deleted note {}", id);

            if let Err(e) = self.app_handle.emit("notes-updated", ()) {
                error!("Failed to emit notes-updated event: {}", e);
            }
        }

        Ok(updated > 0)
    }

    pub async fn retry_sync(&self, id: String) -> Result<()> {
        if !crate::settings::get_sync_enabled(&self.app_handle) {
            debug!("Notes sync is disabled, skipping manual retry");
            return Ok(());
        }

        let note = self.get_note(id.clone()).await?;
        if let Some(note) = note {
            self.mark_note_pending(&id)?;
            self.sync_note(&note).await?;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Note not found"))
        }
    }

    pub async fn trigger_sync(&self) -> Result<()> {
        if !crate::settings::get_sync_enabled(&self.app_handle) {
            debug!("Notes sync is disabled, skipping sync");
            return Ok(());
        }

        info!("Starting notes sync attempt");
        self.emit_debug_log(
            DebugLogSeverity::Info,
            "operational.sync",
            "Starting notes sync attempt".to_string(),
        );

        let notes_to_sync = self.get_notes_to_sync()?;
        debug!("Found {} notes to sync", notes_to_sync.len());

        for note in notes_to_sync {
            self.sync_note(&note).await?;
        }

        info!("Notes sync attempt completed");
        self.emit_debug_log(
            DebugLogSeverity::Info,
            "operational.sync",
            "Notes sync attempt completed".to_string(),
        );
        Ok(())
    }

    fn get_notes_to_sync(&self) -> Result<Vec<Note>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, body, created_at, updated_at, deleted_at, sync_status, sync_attempts, last_sync_at, last_sync_error FROM notes WHERE deleted_at IS NULL AND sync_status IN ('pending', 'failed') ORDER BY updated_at ASC",
        )?;

        let rows = stmt.query_map([], Self::row_to_note)?;
        let mut notes = Vec::new();
        for row in rows {
            notes.push(row?);
        }

        Ok(notes)
    }

    async fn sync_note(&self, note: &Note) -> Result<()> {
        let use_mocked = crate::settings::get_use_mocked_sync(&self.app_handle);

        let sync_result = if use_mocked {
            self.sync_note_mocked(note).await
        } else {
            self.sync_note_real(note).await
        };

        match sync_result {
            Ok(()) => {
                self.update_sync_status(&note.id, "synced", None)?;
                info!("Successfully synced note {}", note.id);
                self.emit_debug_log(
                    DebugLogSeverity::Info,
                    "operational.sync",
                    format!("Successfully synced note {}", note.id),
                );
            }
            Err(e) => {
                let error_msg = e.to_string();
                self.update_sync_status(&note.id, "failed", Some(&error_msg))?;
                error!("Failed to sync note {}: {}", note.id, error_msg);
                self.emit_debug_log(
                    DebugLogSeverity::Error,
                    "operational.sync",
                    format!("Failed to sync note {}: {}", note.id, error_msg),
                );
            }
        }

        Ok(())
    }

    async fn sync_note_mocked(&self, note: &Note) -> Result<()> {
        debug!("Mocked sync for note {}", note.id);

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        debug!("Mocked sync succeeded for note {}", note.id);
        Ok(())
    }

    async fn sync_note_real(&self, note: &Note) -> Result<()> {
        let endpoint = self.resolve_notes_sync_endpoint();

        debug!("Real sync for note {} to endpoint {}", note.id, endpoint);

        let payload = serde_json::json!({
            "note_id": note.id,
            "title": note.title,
            "body": note.body,
            "created_at": note.created_at,
            "updated_at": note.updated_at,
            "deleted_at": note.deleted_at,
        });

        let client = reqwest::Client::new();
        let response = client
            .post(&endpoint)
            .json(&payload)
            .timeout(tokio::time::Duration::from_secs(30))
            .send()
            .await?;

        if response.status().is_success() {
            debug!("Sync succeeded for note {}", note.id);
            Ok(())
        } else {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            Err(anyhow::anyhow!(
                "Sync failed with status {}: {}",
                status,
                error_text
            ))
        }
    }

    fn resolve_notes_sync_endpoint(&self) -> String {
        let endpoint = crate::settings::get_sync_endpoint(&self.app_handle)
            .unwrap_or_else(|| "https://api.example.com/notes/sync".to_string());

        if endpoint.ends_with("/transcripts/sync") {
            endpoint.replace("/transcripts/sync", "/notes/sync")
        } else {
            endpoint
        }
    }

    fn mark_note_pending(&self, note_id: &str) -> Result<()> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE notes SET sync_status = 'pending', sync_attempts = 0, last_sync_at = NULL, last_sync_error = NULL WHERE id = ?1",
            params![note_id],
        )?;
        Ok(())
    }

    fn emit_debug_log(&self, severity: DebugLogSeverity, tag: &str, message: String) {
        if let Some(debug_logs_manager) = self.app_handle.try_state::<Arc<DebugLogsManager>>() {
            let outcome = match severity {
                DebugLogSeverity::Error => TelemetryOutcome::Error,
                DebugLogSeverity::Warn => TelemetryOutcome::Cancelled,
                DebugLogSeverity::Info => TelemetryOutcome::Success,
                DebugLogSeverity::Debug => TelemetryOutcome::Progress,
            };

            let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                level: severity,
                event: "notes.lifecycle".to_string(),
                stage: TelemetryStage::Sync,
                outcome,
                tag: tag.to_string(),
                message,
                source: Some("notes.manager".to_string()),
                context: None,
                session_id: None,
                entity_ids: None,
                duration_ms: None,
                error: None,
                safe_context: None,
            });
        }
    }

    fn update_sync_status(&self, note_id: &str, status: &str, error: Option<&str>) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();

        let current_attempts: i64 = conn.query_row(
            "SELECT sync_attempts FROM notes WHERE id = ?1",
            params![note_id],
            |row| row.get(0),
        )?;

        let new_attempts = if status == "synced" {
            0
        } else {
            current_attempts + 1
        };

        conn.execute(
            "UPDATE notes SET sync_status = ?1, sync_attempts = ?2, last_sync_at = ?3, last_sync_error = ?4 WHERE id = ?5",
            params![status, new_attempts, now, error, note_id],
        )?;

        if let Err(e) = self.app_handle.emit("notes-sync-updated", note_id) {
            error!("Failed to emit notes-sync-updated event: {}", e);
        }

        Ok(())
    }
}
