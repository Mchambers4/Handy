use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEventInput, TelemetryOutcome, TelemetryStage,
};
use anyhow::Result;
use chrono::{DateTime, Local, Utc};
use log::{debug, error, info};
use rusqlite::{params, Connection, OptionalExtension};
use rusqlite_migration::{Migrations, M};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use crate::managers::key_service::{KeyService, open_encrypted_db};
use crate::audio_toolkit::wav_to_bytes;
use crate::managers::recording_crypto::encrypt_recording;
use zeroize::Zeroize;



/// Database migrations for transcription history.
/// Each migration is applied in order. The library tracks which migrations
/// have been applied using SQLite's user_version pragma.
///
/// Note: For users upgrading from tauri-plugin-sql, migrate_from_tauri_plugin_sql()
/// converts the old _sqlx_migrations table tracking to the user_version pragma,
/// ensuring migrations don't re-run on existing databases.
static MIGRATIONS: &[M] = &[
    M::up(
        "CREATE TABLE IF NOT EXISTS transcription_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            file_name TEXT NOT NULL,
            timestamp INTEGER NOT NULL,
            saved BOOLEAN NOT NULL DEFAULT 0,
            title TEXT NOT NULL,
            transcription_text TEXT NOT NULL
        );",
    ),
    M::up("ALTER TABLE transcription_history ADD COLUMN post_processed_text TEXT;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN post_process_prompt TEXT;"),
    M::up(
        "ALTER TABLE transcription_history ADD COLUMN sync_status TEXT NOT NULL DEFAULT 'pending';",
    ),
    M::up("ALTER TABLE transcription_history ADD COLUMN sync_attempts INTEGER NOT NULL DEFAULT 0;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN last_sync_at INTEGER;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN last_sync_error TEXT;"),
    M::up(
        "CREATE TABLE IF NOT EXISTS qa_threads (
            id TEXT PRIMARY KEY,
            transcript_id INTEGER NOT NULL,
            status TEXT NOT NULL,
            step_index INTEGER NOT NULL DEFAULT 0,
            current_question TEXT,
            draft_narrative TEXT,
            last_error TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            FOREIGN KEY(transcript_id) REFERENCES transcription_history(id)
        );",
    ),
    M::up(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_qa_threads_transcript_id
         ON qa_threads(transcript_id);",
    ),
    M::up(
        "CREATE TABLE IF NOT EXISTS qa_entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            thread_id TEXT NOT NULL,
            step_index INTEGER NOT NULL,
            question TEXT NOT NULL,
            answer TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            FOREIGN KEY(thread_id) REFERENCES qa_threads(id)
        );",
    ),
    M::up(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_qa_entries_thread_step
         ON qa_entries(thread_id, step_index);",
    ),
    M::up(
        "CREATE TABLE IF NOT EXISTS qa_pending_questions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            thread_id TEXT NOT NULL,
            field TEXT NOT NULL,
            question TEXT NOT NULL,
            status TEXT NOT NULL,
            order_index INTEGER NOT NULL,
            created_at INTEGER NOT NULL,
            answered_at INTEGER,
            FOREIGN KEY(thread_id) REFERENCES qa_threads(id)
        );",
    ),
    M::up(
        "CREATE INDEX IF NOT EXISTS idx_qa_pending_questions_thread_status
         ON qa_pending_questions(thread_id, status, order_index);",
    ),
    M::up("ALTER TABLE qa_entries ADD COLUMN pending_question_id INTEGER;"),
    M::up("ALTER TABLE qa_entries ADD COLUMN cleaned_at INTEGER;"),
    M::up("UPDATE qa_entries SET cleaned_at = created_at WHERE cleaned_at IS NULL;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN updated_at INTEGER;"),
    M::up("UPDATE transcription_history SET updated_at = timestamp WHERE updated_at IS NULL;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN archived_at INTEGER;"),
    M::up(
        "CREATE INDEX IF NOT EXISTS idx_transcription_history_archived_at
         ON transcription_history(archived_at);",
    ),
    M::up(
        "CREATE INDEX IF NOT EXISTS idx_transcription_history_archived_updated
         ON transcription_history(archived_at, updated_at DESC);",
    ),
    M::up(
        "CREATE TABLE IF NOT EXISTS report_versions (
            id TEXT PRIMARY KEY,
            history_entry_id INTEGER NOT NULL,
            version_number INTEGER NOT NULL,
            status TEXT NOT NULL,
            source_type TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            content TEXT NOT NULL,
            manual_modified INTEGER NOT NULL DEFAULT 0,
            metadata_json TEXT,
            FOREIGN KEY(history_entry_id) REFERENCES transcription_history(id)
        );",
    ),
    M::up(
        "CREATE INDEX IF NOT EXISTS idx_report_versions_history_entry_id
         ON report_versions(history_entry_id);",
    ),
    M::up(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_report_versions_history_entry_version
         ON report_versions(history_entry_id, version_number);",
    ),
    M::up(
        "ALTER TABLE transcription_history ADD COLUMN record_state TEXT NOT NULL DEFAULT 'active';",
    ),
    M::up(
        "UPDATE transcription_history
         SET record_state = CASE
             WHEN archived_at IS NOT NULL THEN 'archived'
             ELSE 'active'
         END
         WHERE record_state IS NULL OR record_state = '';",
    ),
    M::up(
        "CREATE INDEX IF NOT EXISTS idx_transcription_history_record_state_updated
         ON transcription_history(record_state, updated_at DESC);",
    ),
    M::up("ALTER TABLE transcription_history ADD COLUMN pass_on_at INTEGER;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN pass_on_officer_name TEXT;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN pass_on_narrative TEXT;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN pass_on_final_version_id TEXT;"),
    M::up(
        "CREATE INDEX IF NOT EXISTS idx_transcription_history_pass_on_at
         ON transcription_history(pass_on_at DESC);",
    ),
    M::up("ALTER TABLE transcription_history ADD COLUMN transcript_clean TEXT;"),
    M::up("ALTER TABLE transcription_history ADD COLUMN transcript_json TEXT;"),
    M::up(
        "CREATE TABLE IF NOT EXISTS encryption_metadata (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            key_version INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            last_verified_at TEXT
        );",
    ),
    M::up("ALTER TABLE transcription_history ADD COLUMN wrapped_dek BLOB;"),
    M::up(
        "CREATE TABLE IF NOT EXISTS qa_audio_dek_cache (
            cache_key TEXT PRIMARY KEY,
            wrapped_dek BLOB NOT NULL
        );"
    ),
];

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct HistoryEntry {
    pub id: i64,
    pub file_name: String,
    pub timestamp: i64,
    pub updated_at: i64,
    pub archived_at: Option<i64>,
    pub saved: bool,
    pub title: String,
    pub transcription_text: String,
    pub post_processed_text: Option<String>,
    pub post_process_prompt: Option<String>,
    pub transcript_clean: Option<String>,
    pub transcript_json: Option<String>,
    pub draft_narrative: Option<String>,
    pub qa_thread_id: Option<String>,
    pub qa_status: Option<String>,
    pub qa_current_question: Option<String>,
    pub qa_last_error: Option<String>,
    pub sync_status: String,
    pub sync_attempts: i64,
    pub last_sync_at: Option<i64>,
    pub last_sync_error: Option<String>,
}

pub struct HistoryManager {
    app_handle: AppHandle,
    recordings_dir: PathBuf,
    db_path: PathBuf,
    key_service: Arc<KeyService>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct ArchivedListQuery {
    pub limit: Option<usize>,
    pub offset: usize,
    pub query: Option<String>,
    pub date_from: Option<i64>,
    pub date_to: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct PassOnEntry {
    pub id: i64,
    pub title: String,
    pub timestamp: i64,
    pub updated_at: i64,
    pub pass_on_at: i64,
    pub officer_name: String,
    pub narrative: String,
    pub final_version_id: Option<String>,
}

impl HistoryManager {
    pub fn format_transcript_text(timestamp: i64, text: &str) -> String {
        let label = Self::format_timestamp_label(timestamp);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return label;
        }
        format!("{}\n{}", label, trimmed)
    }

    #[allow(dead_code)]
    pub fn format_initial_transcript_text(text: &str) -> String {
        text.trim().to_string()
    }

    pub fn new(app_handle: &AppHandle, key_service: Arc<KeyService>) -> Result<Self> {
        // Create recordings directory in app data dir
        let app_data_dir = app_handle.path().app_data_dir()?;
        let recordings_dir = app_data_dir.join("recordings");
        let db_path = app_data_dir.join("history.db");

        // Ensure recordings directory exists
        if !recordings_dir.exists() {
            fs::create_dir_all(&recordings_dir)?;
            debug!("Created recordings directory: {:?}", recordings_dir);
        }

        let manager = Self {
            app_handle: app_handle.clone(),
            recordings_dir,
            db_path,
            key_service,
        };

        // Initialize database and run migrations synchronously
        manager.init_database()?;

        Ok(manager)
    }

    fn init_database(&self) -> Result<()> {
        info!("Initializing database at {:?}", self.db_path);

        let mut conn = open_encrypted_db(&self.db_path, &self.key_service)?;

        // Handle migration from tauri-plugin-sql to rusqlite_migration
        // tauri-plugin-sql used _sqlx_migrations table, rusqlite_migration uses user_version pragma
        self.migrate_from_tauri_plugin_sql(&conn)?;

        // Create migrations object and run to latest version
        let migrations = Migrations::new(MIGRATIONS.to_vec());

        // Validate migrations in debug builds
        #[cfg(debug_assertions)]
        migrations.validate().expect("Invalid migrations");

        // Get current version before migration
        let version_before: i32 =
            conn.pragma_query_value(None, "user_version", |row: &rusqlite::Row| row.get(0))?;
        debug!("Database version before migration: {}", version_before);

        // Apply any pending migrations
        migrations.to_latest(&mut conn)?;

        // Get version after migration
        let version_after: i32 = conn.pragma_query_value(None, "user_version", |row: &rusqlite::Row| row.get(0))?;

        if version_after > version_before {
            info!(
                "Database migrated from version {} to {}",
                version_before, version_after
            );
        } else {
            debug!("Database already at latest version {}", version_after);
        }

        Ok(())
    }

    /// Migrate from tauri-plugin-sql's migration tracking to rusqlite_migration's.
    /// tauri-plugin-sql used a _sqlx_migrations table, while rusqlite_migration uses
    /// SQLite's user_version pragma. This function checks if the old system was in use
    /// and sets the user_version accordingly so migrations don't re-run.
    fn migrate_from_tauri_plugin_sql(&self, conn: &Connection) -> Result<()> {
        // Check if the old _sqlx_migrations table exists
        let has_sqlx_migrations: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='_sqlx_migrations'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !has_sqlx_migrations {
            return Ok(());
        }

        // Check current user_version
        let current_version: i32 =
            conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

        if current_version > 0 {
            // Already migrated to rusqlite_migration system
            return Ok(());
        }

        // Get the highest version from the old migrations table
        let old_version: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations WHERE success = 1",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if old_version > 0 {
            info!(
                "Migrating from tauri-plugin-sql (version {}) to rusqlite_migration",
                old_version
            );

            // Set user_version to match the old migration state
            conn.pragma_update(None, "user_version", old_version)?;

            // Optionally drop the old migrations table (keeping it doesn't hurt)
            // conn.execute("DROP TABLE IF EXISTS _sqlx_migrations", [])?;

            info!(
                "Migration tracking converted: user_version set to {}",
                old_version
            );
        }

        Ok(())
    }

    fn get_connection(&self) -> Result<Connection> {
        Ok(open_encrypted_db(&self.db_path, &self.key_service)?)
    }

    /// Save a transcription to history (both database and WAV file)
    pub async fn save_transcription(
        &self,
        audio_samples: Vec<f32>,
        transcription_text: String,
        post_processed_text: Option<String>,
        post_process_prompt: Option<String>,
    ) -> Result<i64> {
        let timestamp = Utc::now().timestamp();
        let file_name = format!("bp-{}.bpaud", timestamp);
        let title = self.format_timestamp_title(timestamp);
        let transcription_text = Self::format_transcript_text(timestamp, &transcription_text);
        let post_processed_text =
            post_processed_text.map(|text| Self::format_transcript_text(timestamp, &text));

        // Save WAV file
        // Get WAV bytes in memory
        let wav_bytes = wav_to_bytes(&audio_samples)?;

        // Generate DEK
        let (mut plaintext_dek, wrapped_dek) = self.key_service.generate_wrapped_dek()
            .map_err(|e| anyhow::anyhow!("Failed to generate DEK: {:?}", e))?;

        // Encrypt recording
        let entry_id_str = timestamp.to_string();
        let encrypted = encrypt_recording(&wav_bytes, &plaintext_dek, 1u16, &entry_id_str)
            .map_err(|e| anyhow::anyhow!("Failed to encrypt recording: {:?}", e))?;

        // Zeroize DEK
        plaintext_dek.zeroize();

        // Write encrypted file atomically
        let tmp_path = self.recordings_dir.join(format!("bp-{}.bpaud.tmp", timestamp));
        let final_path = self.recordings_dir.join(&file_name);
        std::fs::write(&tmp_path, &encrypted)?;
        std::fs::rename(&tmp_path, &final_path)?;

        // Save to database
        let entry_id = self.save_to_database(
            file_name,
            timestamp,
            title,
            transcription_text,
            post_processed_text,
            post_process_prompt,
            wrapped_dek,
        )?;

        // Clean up old entries
        self.cleanup_old_entries()?;

        // Emit history updated event
        if let Err(e) = self.app_handle.emit("history-updated", ()) {
            error!("Failed to emit history-updated event: {}", e);
        }

        Ok(entry_id)
    }

    pub async fn replace_entry_audio(&self, entry_id: i64, audio_samples: Vec<f32>) -> Result<()> {
        let conn = self.get_connection()?;
        let old_file_name: Option<String> = conn
            .query_row(
                "SELECT file_name FROM transcription_history WHERE id = ?1",
                params![entry_id],
                |row| row.get(0),
            )
            .optional()?;







            let timestamp = Utc::now().timestamp();
            let file_name = format!("bp-{}.bpaud", timestamp);
            
            let wav_bytes = wav_to_bytes(&audio_samples)?;
            
            let (mut plaintext_dek, wrapped_dek) = self.key_service.generate_wrapped_dek()
                .map_err(|e| anyhow::anyhow!("Failed to generate DEK: {:?}", e))?;
            
            let entry_id_str = timestamp.to_string();
            let encrypted = encrypt_recording(&wav_bytes, &plaintext_dek, 1u16, &entry_id_str)
                .map_err(|e| anyhow::anyhow!("Failed to encrypt recording: {:?}", e))?;
            
            plaintext_dek.zeroize();
            
            let tmp_path = self.recordings_dir.join(format!("bp-{}.bpaud.tmp", timestamp));
            let final_path = self.recordings_dir.join(&file_name);
            std::fs::write(&tmp_path, &encrypted)?;
            std::fs::rename(&tmp_path, &final_path)?;









        conn.execute(
            "UPDATE transcription_history SET file_name = ?1, updated_at = ?2 WHERE id = ?3",
            params![file_name, Utc::now().timestamp(), entry_id , wrapped_dek],
        )?;

        if let Some(old_file_name) = old_file_name {
            if old_file_name != file_name {
                let old_path = self.recordings_dir.join(old_file_name);
                if old_path.exists() {
                    if let Err(e) = fs::remove_file(&old_path) {
                        error!("Failed to delete old WAV file: {}", e);
                    }
                }
            }
        }

        if let Err(e) = self.app_handle.emit("history-updated", ()) {
            error!("Failed to emit history-updated event: {}", e);
        }

        Ok(())
    }

    fn save_to_database(
        &self,
        file_name: String,
        timestamp: i64,
        title: String,
        transcription_text: String,
        post_processed_text: Option<String>,
        post_process_prompt: Option<String>,
        wrapped_dek: Vec<u8>,
    
    ) -> Result<i64> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO transcription_history (
                file_name,
                timestamp,
                updated_at,
                archived_at,
                saved,
                title,
                transcription_text,
                post_processed_text,
                post_process_prompt,
                transcript_clean,
                transcript_json,
                sync_status,
                sync_attempts,
                last_sync_at,
                last_sync_error,
                wrapped_dek
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                file_name,
                timestamp,
                timestamp,
                Option::<i64>::None,
                false,
                title,
                transcription_text,
                post_processed_text,
                post_process_prompt,
                Option::<String>::None,
                Option::<String>::None,
                "pending",
                0,
                Option::<i64>::None,
                Option::<String>::None,
                wrapped_dek,
            ],
        )?;

        debug!("Saved transcription to database");
        Ok(conn.last_insert_rowid())
    }

    pub fn cleanup_old_entries(&self) -> Result<()> {
        let retention_period = crate::settings::get_recording_retention_period(&self.app_handle);

        match retention_period {
            crate::settings::RecordingRetentionPeriod::Never => {
                // Don't delete anything
                return Ok(());
            }
            crate::settings::RecordingRetentionPeriod::PreserveLimit => {
                // Use the old count-based logic with history_limit
                let limit = crate::settings::get_history_limit(&self.app_handle);
                return self.cleanup_by_count(limit);
            }
            _ => {
                // Use time-based logic
                return self.cleanup_by_time(retention_period);
            }
        }
    }

    fn delete_entries_and_files(&self, entries: &[(i64, String)]) -> Result<usize> {
        if entries.is_empty() {
            return Ok(0);
        }

        let conn = self.get_connection()?;
        let mut deleted_count = 0;

        for (id, file_name) in entries {
            // Delete database entry
            conn.execute(
                "DELETE FROM transcription_history WHERE id = ?1",
                params![id],
            )?;

            // Delete WAV file
            let file_path = self.recordings_dir.join(file_name);
            if file_path.exists() {
                if let Err(e) = fs::remove_file(&file_path) {
                    error!("Failed to delete WAV file {}: {}", file_name, e);
                } else {
                    debug!("Deleted old WAV file: {}", file_name);
                    deleted_count += 1;
                }
            }
        }

        Ok(deleted_count)
    }

    fn cleanup_by_count(&self, limit: usize) -> Result<()> {
        let conn = self.get_connection()?;

        // Get all entries that are not saved, ordered by timestamp desc
        let mut stmt = conn.prepare(
            "SELECT id, file_name FROM transcription_history WHERE saved = 0 ORDER BY timestamp DESC"
        )?;

        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, i64>("id")?, row.get::<_, String>("file_name")?))
        })?;

        let mut entries: Vec<(i64, String)> = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        if entries.len() > limit {
            let entries_to_delete = &entries[limit..];
            let deleted_count = self.delete_entries_and_files(entries_to_delete)?;

            if deleted_count > 0 {
                debug!("Cleaned up {} old history entries by count", deleted_count);
            }
        }

        Ok(())
    }

    fn cleanup_by_time(
        &self,
        retention_period: crate::settings::RecordingRetentionPeriod,
    ) -> Result<()> {
        let conn = self.get_connection()?;

        // Calculate cutoff timestamp (current time minus retention period)
        let now = Utc::now().timestamp();
        let cutoff_timestamp = match retention_period {
            crate::settings::RecordingRetentionPeriod::Days3 => now - (3 * 24 * 60 * 60), // 3 days in seconds
            crate::settings::RecordingRetentionPeriod::Weeks2 => now - (2 * 7 * 24 * 60 * 60), // 2 weeks in seconds
            crate::settings::RecordingRetentionPeriod::Months3 => now - (3 * 30 * 24 * 60 * 60), // 3 months in seconds (approximate)
            _ => unreachable!("Should not reach here"),
        };

        // Get all unsaved entries older than the cutoff timestamp
        let mut stmt = conn.prepare(
            "SELECT id, file_name FROM transcription_history WHERE saved = 0 AND timestamp < ?1",
        )?;

        let rows = stmt.query_map(params![cutoff_timestamp], |row| {
            Ok((row.get::<_, i64>("id")?, row.get::<_, String>("file_name")?))
        })?;

        let mut entries_to_delete: Vec<(i64, String)> = Vec::new();
        for row in rows {
            entries_to_delete.push(row?);
        }

        let deleted_count = self.delete_entries_and_files(&entries_to_delete)?;

        if deleted_count > 0 {
            debug!(
                "Cleaned up {} old history entries based on retention period",
                deleted_count
            );
        }

        Ok(())
    }

    pub fn get_cleanup_transcript_data(
        &self,
        id: i64,
    ) -> Result<Option<(Option<String>, Option<String>)>> {
        let conn = self.get_connection()?;
        let data = conn
            .query_row(
                "SELECT transcript_clean, transcript_json FROM transcription_history WHERE id = ?1",
                params![id],
                |row| Ok((row.get("transcript_clean")?, row.get("transcript_json")?)),
            )
            .optional()?;

        Ok(data)
    }

    pub fn upsert_cleanup_transcript_data(
        &self,
        id: i64,
        transcript_json: Option<String>,
        transcript_clean: Option<String>,
        title: Option<String>,
    ) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        let cleaned_title = title.and_then(|value| {
            let trimmed = value.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });

        conn.execute(
            "UPDATE transcription_history
             SET transcript_json = COALESCE(?1, transcript_json),
                 transcript_clean = COALESCE(?2, transcript_clean),
                 title = COALESCE(?3, title),
                 updated_at = ?4
             WHERE id = ?5",
            params![transcript_json, transcript_clean, cleaned_title, now, id],
        )?;

        if let Err(e) = self.app_handle.emit("history-updated", ()) {
            error!("Failed to emit history-updated event: {}", e);
        }

        Ok(())
    }

    pub async fn get_history_entries(&self) -> Result<Vec<HistoryEntry>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
                    "SELECT h.id, h.file_name, h.timestamp, COALESCE(h.updated_at, h.timestamp) AS updated_at, h.archived_at,
                        h.saved, h.title, h.transcription_text, h.post_processed_text, h.post_process_prompt, h.transcript_clean, h.transcript_json,
                        q.draft_narrative, q.id as qa_thread_id, q.status as qa_status, q.current_question as qa_current_question, q.last_error as qa_last_error,
                    h.sync_status, h.sync_attempts, h.last_sync_at, h.last_sync_error
             FROM transcription_history h
             LEFT JOIN qa_threads q ON q.transcript_id = h.id
               WHERE h.record_state = 'active'
             ORDER BY h.timestamp DESC"
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(HistoryEntry {
                id: row.get("id")?,
                file_name: row.get("file_name")?,
                timestamp: row.get("timestamp")?,
                updated_at: row.get("updated_at")?,
                archived_at: row.get("archived_at")?,
                saved: row.get("saved")?,
                title: row.get("title")?,
                transcription_text: row.get("transcription_text")?,
                post_processed_text: row.get("post_processed_text")?,
                post_process_prompt: row.get("post_process_prompt")?,
                transcript_clean: row.get("transcript_clean")?,
                transcript_json: row.get("transcript_json")?,
                draft_narrative: row.get("draft_narrative")?,
                qa_thread_id: row.get("qa_thread_id")?,
                qa_status: row.get("qa_status")?,
                qa_current_question: row.get("qa_current_question")?,
                qa_last_error: row.get("qa_last_error")?,
                sync_status: row.get("sync_status")?,
                sync_attempts: row.get("sync_attempts")?,
                last_sync_at: row.get("last_sync_at")?,
                last_sync_error: row.get("last_sync_error")?,
            })
        })?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        Ok(entries)
    }

    #[allow(dead_code)]
    pub fn has_needs_attention_entries(&self) -> Result<bool> {
        Ok(self.get_first_needs_attention_entry()?.is_some())
    }

    #[allow(dead_code)]
    pub fn get_first_needs_attention_entry(&self) -> Result<Option<HistoryEntry>> {
        let conn = self.get_connection()?;
        Self::get_first_needs_attention_entry_with_conn(&conn)
    }

    fn get_first_needs_attention_entry_with_conn(
        conn: &Connection,
    ) -> Result<Option<HistoryEntry>> {
        let mut stmt = conn.prepare(
            "SELECT h.id, h.file_name, h.timestamp, COALESCE(h.updated_at, h.timestamp) AS updated_at, h.archived_at,
                    h.saved, h.title, h.transcription_text, h.post_processed_text, h.post_process_prompt, h.transcript_clean, h.transcript_json,
                    q.draft_narrative, q.id as qa_thread_id, q.status as qa_status, q.current_question as qa_current_question, q.last_error as qa_last_error,
                    h.sync_status, h.sync_attempts, h.last_sync_at, h.last_sync_error
             FROM transcription_history h
             INNER JOIN qa_threads q ON q.transcript_id = h.id
             WHERE h.record_state = 'active'
                                AND (
                                    q.status = 'needs_answer'
                                OR EXISTS (
                                        SELECT 1
                                        FROM qa_pending_questions p
                                        WHERE p.thread_id = q.id
                                            AND (p.status = 'unanswered' OR p.status IS NULL)
                                )
                                )
             ORDER BY h.timestamp DESC, h.id DESC
             LIMIT 1",
        )?;

        let entry = stmt
            .query_row([], |row| {
                Ok(HistoryEntry {
                    id: row.get("id")?,
                    file_name: row.get("file_name")?,
                    timestamp: row.get("timestamp")?,
                    updated_at: row.get("updated_at")?,
                    archived_at: row.get("archived_at")?,
                    saved: row.get("saved")?,
                    title: row.get("title")?,
                    transcription_text: row.get("transcription_text")?,
                    post_processed_text: row.get("post_processed_text")?,
                    post_process_prompt: row.get("post_process_prompt")?,
                    transcript_clean: row.get("transcript_clean")?,
                    transcript_json: row.get("transcript_json")?,
                    draft_narrative: row.get("draft_narrative")?,
                    qa_thread_id: row.get("qa_thread_id")?,
                    qa_status: row.get("qa_status")?,
                    qa_current_question: row.get("qa_current_question")?,
                    qa_last_error: row.get("qa_last_error")?,
                    sync_status: row.get("sync_status")?,
                    sync_attempts: row.get("sync_attempts")?,
                    last_sync_at: row.get("last_sync_at")?,
                    last_sync_error: row.get("last_sync_error")?,
                })
            })
            .optional()?;

        Ok(entry)
    }

    #[cfg(test)]
    fn get_latest_entry_with_conn(conn: &Connection) -> Result<Option<HistoryEntry>> {
        let mut stmt = conn.prepare(
                    "SELECT h.id, h.file_name, h.timestamp, COALESCE(h.updated_at, h.timestamp) AS updated_at, h.archived_at,
                        h.saved, h.title, h.transcription_text, h.post_processed_text, h.post_process_prompt, h.transcript_clean, h.transcript_json,
                        q.draft_narrative, q.id as qa_thread_id, q.status as qa_status, q.current_question as qa_current_question, q.last_error as qa_last_error,
                    h.sync_status, h.sync_attempts, h.last_sync_at, h.last_sync_error
             FROM transcription_history h
             LEFT JOIN qa_threads q ON q.transcript_id = h.id
             ORDER BY h.timestamp DESC
             LIMIT 1",
        )?;

        let entry = stmt
            .query_row([], |row| {
                Ok(HistoryEntry {
                    id: row.get("id")?,
                    file_name: row.get("file_name")?,
                    timestamp: row.get("timestamp")?,
                    updated_at: row.get("updated_at")?,
                    archived_at: row.get("archived_at")?,
                    saved: row.get("saved")?,
                    title: row.get("title")?,
                    transcription_text: row.get("transcription_text")?,
                    post_processed_text: row.get("post_processed_text")?,
                    post_process_prompt: row.get("post_process_prompt")?,
                    transcript_clean: row.get("transcript_clean")?,
                    transcript_json: row.get("transcript_json")?,
                    draft_narrative: row.get("draft_narrative")?,
                    qa_thread_id: row.get("qa_thread_id")?,
                    qa_status: row.get("qa_status")?,
                    qa_current_question: row.get("qa_current_question")?,
                    qa_last_error: row.get("qa_last_error")?,
                    sync_status: row.get("sync_status")?,
                    sync_attempts: row.get("sync_attempts")?,
                    last_sync_at: row.get("last_sync_at")?,
                    last_sync_error: row.get("last_sync_error")?,
                })
            })
            .optional()?;

        Ok(entry)
    }

    pub async fn toggle_saved_status(&self, id: i64) -> Result<()> {
        let conn = self.get_connection()?;

        // Get current saved status
        let current_saved: bool = conn.query_row(
            "SELECT saved FROM transcription_history WHERE id = ?1",
            params![id],
            |row| row.get("saved"),
        )?;

        let new_saved = !current_saved;

        conn.execute(
            "UPDATE transcription_history SET saved = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_saved, Utc::now().timestamp(), id],
        )?;

        debug!("Toggled saved status for entry {}: {}", id, new_saved);

        // Emit history updated event
        if let Err(e) = self.app_handle.emit("history-updated", ()) {
            error!("Failed to emit history-updated event: {}", e);
        }

        Ok(())
    }

    pub fn get_audio_file_path(&self, file_name: &str) -> PathBuf {
        self.recordings_dir.join(file_name)
    }

    pub async fn get_audio_file_bytes(
        &self,
        entry_id: &str,
        key_service: &crate::managers::key_service::KeyService,
    ) -> anyhow::Result<Vec<u8>> {
        let conn = self.get_connection()?;
    
        let (file_name, wrapped_dek, timestamp): (String, Vec<u8>, i64) = conn.query_row(
            "SELECT file_name, wrapped_dek, timestamp FROM transcription_history WHERE id = ?1",
            rusqlite::params![entry_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
    
        let container = std::fs::read(self.recordings_dir.join(&file_name))?;
    
        let dek = key_service.unwrap_dek(&wrapped_dek)
            .map_err(|e| anyhow::anyhow!("Failed to unwrap DEK: {:?}", e))?;

        let wav_bytes = crate::managers::recording_crypto::decrypt_recording(&container, &dek, &timestamp.to_string())
        .map_err(|e| anyhow::anyhow!("Failed to decrypt recording: {:?}", e))?;
    
        Ok(wav_bytes)
    }












    pub async fn archive_entry(&self, id: i64) -> Result<bool> {
        let conn = self.get_connection()?;
        let changed = Self::archive_entry_with_conn(&conn, id)?;

        if changed {
            if let Err(e) = self.app_handle.emit("history-updated", ()) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }

        Ok(changed)
    }

    fn archive_entry_with_conn(conn: &Connection, id: i64) -> Result<bool> {
        let existing_state: Option<String> = conn
            .query_row(
                "SELECT record_state FROM transcription_history WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(current_state) = existing_state else {
            anyhow::bail!("History entry not found");
        };

        if current_state == "archived" {
            return Ok(false);
        }

        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE transcription_history
             SET record_state = 'archived',
                 archived_at = ?1,
                 pass_on_at = NULL,
                 pass_on_officer_name = NULL,
                 pass_on_narrative = NULL,
                 pass_on_final_version_id = NULL,
                 updated_at = ?2
             WHERE id = ?3",
            params![now, now, id],
        )?;

        Ok(true)
    }

    pub async fn unarchive_entry(&self, id: i64) -> Result<bool> {
        let conn = self.get_connection()?;
        let changed = Self::unarchive_entry_with_conn(&conn, id)?;

        if changed {
            if let Err(e) = self.app_handle.emit("history-updated", ()) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }

        Ok(changed)
    }

    fn unarchive_entry_with_conn(conn: &Connection, id: i64) -> Result<bool> {
        let existing_state: Option<String> = conn
            .query_row(
                "SELECT record_state FROM transcription_history WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(current_state) = existing_state else {
            anyhow::bail!("History entry not found");
        };

        if current_state != "archived" {
            return Ok(false);
        }

        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE transcription_history
             SET record_state = 'active',
                 archived_at = NULL,
                 pass_on_at = NULL,
                 pass_on_officer_name = NULL,
                 pass_on_narrative = NULL,
                 pass_on_final_version_id = NULL,
                 updated_at = ?1
             WHERE id = ?2",
            params![now, id],
        )?;

        Ok(true)
    }

    pub async fn list_archived_entries(
        &self,
        query: ArchivedListQuery,
    ) -> Result<(Vec<HistoryEntry>, bool)> {
        let conn = self.get_connection()?;
        Self::list_archived_entries_with_conn(&conn, query)
    }

    fn list_archived_entries_with_conn(
        conn: &Connection,
        query: ArchivedListQuery,
    ) -> Result<(Vec<HistoryEntry>, bool)> {
        let limit = query.limit.unwrap_or(50).clamp(1, 50) as i64;
        let fetch_limit = limit + 1;
        let offset = query.offset as i64;
        let search = query
            .query
            .as_ref()
            .map(|q| q.trim())
            .filter(|q| !q.is_empty());

        let mut stmt = conn.prepare(
            "SELECT h.id, h.file_name, h.timestamp, COALESCE(h.updated_at, h.timestamp) AS updated_at, h.archived_at,
                    h.saved, h.title, h.transcription_text, h.post_processed_text, h.post_process_prompt, h.transcript_clean, h.transcript_json,
                    q.draft_narrative, q.id as qa_thread_id, q.status as qa_status, q.current_question as qa_current_question, q.last_error as qa_last_error,
                    h.sync_status, h.sync_attempts, h.last_sync_at, h.last_sync_error
             FROM transcription_history h
             LEFT JOIN qa_threads q ON q.transcript_id = h.id
               WHERE h.record_state = 'archived'
               AND (?1 IS NULL
                    OR instr(h.transcription_text, ?1) > 0
                                        OR EXISTS (
                                            SELECT 1
                                            FROM report_versions rv
                                            WHERE rv.history_entry_id = h.id
                                                AND instr(COALESCE(rv.content, ''), ?1) > 0
                                        ))
               AND (?2 IS NULL OR h.archived_at >= ?2)
               AND (?3 IS NULL OR h.archived_at <= ?3)
               ORDER BY h.timestamp DESC, h.id DESC
             LIMIT ?4 OFFSET ?5",
        )?;

        let rows = stmt.query_map(
            params![search, query.date_from, query.date_to, fetch_limit, offset],
            |row| {
                Ok(HistoryEntry {
                    id: row.get("id")?,
                    file_name: row.get("file_name")?,
                    timestamp: row.get("timestamp")?,
                    updated_at: row.get("updated_at")?,
                    archived_at: row.get("archived_at")?,
                    saved: row.get("saved")?,
                    title: row.get("title")?,
                    transcription_text: row.get("transcription_text")?,
                    post_processed_text: row.get("post_processed_text")?,
                    post_process_prompt: row.get("post_process_prompt")?,
                    transcript_clean: row.get("transcript_clean")?,
                    transcript_json: row.get("transcript_json")?,
                    draft_narrative: row.get("draft_narrative")?,
                    qa_thread_id: row.get("qa_thread_id")?,
                    qa_status: row.get("qa_status")?,
                    qa_current_question: row.get("qa_current_question")?,
                    qa_last_error: row.get("qa_last_error")?,
                    sync_status: row.get("sync_status")?,
                    sync_attempts: row.get("sync_attempts")?,
                    last_sync_at: row.get("last_sync_at")?,
                    last_sync_error: row.get("last_sync_error")?,
                })
            },
        )?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        let has_next = entries.len() > limit as usize;
        if has_next {
            entries.truncate(limit as usize);
        }

        Ok((entries, has_next))
    }

    pub async fn mark_entry_passed_on(
        &self,
        id: i64,
        officer_name: &str,
        narrative: &str,
        final_version_id: &str,
    ) -> Result<bool> {
        let conn = self.get_connection()?;
        let changed = Self::mark_entry_passed_on_with_conn(
            &conn,
            id,
            officer_name,
            narrative,
            final_version_id,
        )?;

        if changed {
            if let Err(e) = self.app_handle.emit("history-updated", ()) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }

        Ok(changed)
    }

    fn mark_entry_passed_on_with_conn(
        conn: &Connection,
        id: i64,
        officer_name: &str,
        narrative: &str,
        final_version_id: &str,
    ) -> Result<bool> {
        let existing_state: Option<String> = conn
            .query_row(
                "SELECT record_state FROM transcription_history WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(current_state) = existing_state else {
            anyhow::bail!("History entry not found");
        };

        if current_state == "passed_on" {
            return Ok(false);
        }

        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE transcription_history
             SET record_state = 'passed_on',
                 archived_at = ?1,
                 pass_on_at = ?1,
                 pass_on_officer_name = ?2,
                 pass_on_narrative = ?3,
                 pass_on_final_version_id = ?4,
                 updated_at = ?1
             WHERE id = ?5",
            params![
                now,
                officer_name.trim(),
                narrative.trim(),
                final_version_id,
                id
            ],
        )?;

        Ok(true)
    }

    pub async fn retract_pass_on_entry(&self, id: i64) -> Result<bool> {
        let conn = self.get_connection()?;
        let changed = Self::retract_pass_on_entry_with_conn(&conn, id)?;

        if changed {
            if let Err(e) = self.app_handle.emit("history-updated", ()) {
                error!("Failed to emit history-updated event: {}", e);
            }
        }

        Ok(changed)
    }

    fn retract_pass_on_entry_with_conn(conn: &Connection, id: i64) -> Result<bool> {
        let existing_state: Option<String> = conn
            .query_row(
                "SELECT record_state FROM transcription_history WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(current_state) = existing_state else {
            anyhow::bail!("History entry not found");
        };

        if current_state != "passed_on" {
            return Ok(false);
        }

        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE transcription_history
             SET record_state = 'active',
                 archived_at = NULL,
                 pass_on_at = NULL,
                 pass_on_officer_name = NULL,
                 pass_on_narrative = NULL,
                 pass_on_final_version_id = NULL,
                 updated_at = ?1
             WHERE id = ?2",
            params![now, id],
        )?;

        Ok(true)
    }

    pub async fn list_pass_on_entries(
        &self,
        query: ArchivedListQuery,
    ) -> Result<(Vec<PassOnEntry>, bool)> {
        let conn = self.get_connection()?;
        Self::list_pass_on_entries_with_conn(&conn, query)
    }

    fn list_pass_on_entries_with_conn(
        conn: &Connection,
        query: ArchivedListQuery,
    ) -> Result<(Vec<PassOnEntry>, bool)> {
        let limit = query.limit.unwrap_or(50).clamp(1, 50) as i64;
        let fetch_limit = limit + 1;
        let offset = query.offset as i64;
        let search = query
            .query
            .as_ref()
            .map(|q| q.trim())
            .filter(|q| !q.is_empty());

        let mut stmt = conn.prepare(
            "SELECT id,
                    title,
                    timestamp,
                    COALESCE(updated_at, timestamp) AS updated_at,
                    pass_on_at,
                    COALESCE(pass_on_officer_name, '') AS pass_on_officer_name,
                    COALESCE(pass_on_narrative, '') AS pass_on_narrative,
                    pass_on_final_version_id
             FROM transcription_history
             WHERE record_state = 'passed_on'
               AND pass_on_at IS NOT NULL
               AND (?1 IS NULL
                                        OR instr(COALESCE(pass_on_narrative, ''), ?1) > 0)
               AND (?2 IS NULL OR pass_on_at >= ?2)
               AND (?3 IS NULL OR pass_on_at <= ?3)
             ORDER BY pass_on_at DESC, id DESC
             LIMIT ?4 OFFSET ?5",
        )?;

        let rows = stmt.query_map(
            params![search, query.date_from, query.date_to, fetch_limit, offset],
            |row| {
                Ok(PassOnEntry {
                    id: row.get("id")?,
                    title: row.get("title")?,
                    timestamp: row.get("timestamp")?,
                    updated_at: row.get("updated_at")?,
                    pass_on_at: row.get("pass_on_at")?,
                    officer_name: row.get("pass_on_officer_name")?,
                    narrative: row.get("pass_on_narrative")?,
                    final_version_id: row.get("pass_on_final_version_id")?,
                })
            },
        )?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        let has_next = entries.len() > limit as usize;
        if has_next {
            entries.truncate(limit as usize);
        }

        Ok((entries, has_next))
    }

    /// Trigger a sync attempt for all pending and failed entries
    pub async fn trigger_sync(&self) -> Result<()> {
        // Check if sync is enabled
        if !crate::settings::get_sync_enabled(&self.app_handle) {
            debug!("Sync is disabled, skipping sync");
            return Ok(());
        }

        info!("Starting sync attempt");
        self.emit_debug_log(
            DebugLogSeverity::Info,
            "operational.sync",
            "Starting sync attempt".to_string(),
        );

        // Get entries that need syncing (pending or failed status)
        let entries_to_sync = self.get_entries_to_sync()?;

        debug!("Found {} entries to sync", entries_to_sync.len());

        // Process each entry sequentially with retry/backoff
        for entry in entries_to_sync {
            self.sync_entry(&entry).await?;
        }

        info!("Sync attempt completed");
        self.emit_debug_log(
            DebugLogSeverity::Info,
            "operational.sync",
            "Sync attempt completed".to_string(),
        );
        Ok(())
    }

    fn get_entries_to_sync(&self) -> Result<Vec<HistoryEntry>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
                    "SELECT h.id, h.file_name, h.timestamp, COALESCE(h.updated_at, h.timestamp) AS updated_at, h.archived_at,
                        h.saved, h.title, h.transcription_text, h.post_processed_text, h.post_process_prompt, h.transcript_clean, h.transcript_json,
                        q.draft_narrative, q.id as qa_thread_id, q.status as qa_status, q.current_question as qa_current_question, q.last_error as qa_last_error,
                    h.sync_status, h.sync_attempts, h.last_sync_at, h.last_sync_error
             FROM transcription_history h
             LEFT JOIN qa_threads q ON q.transcript_id = h.id
             WHERE h.sync_status IN ('pending', 'failed')
             ORDER BY h.timestamp ASC",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(HistoryEntry {
                id: row.get("id")?,
                file_name: row.get("file_name")?,
                timestamp: row.get("timestamp")?,
                updated_at: row.get("updated_at")?,
                archived_at: row.get("archived_at")?,
                saved: row.get("saved")?,
                title: row.get("title")?,
                transcription_text: row.get("transcription_text")?,
                post_processed_text: row.get("post_processed_text")?,
                post_process_prompt: row.get("post_process_prompt")?,
                transcript_clean: row.get("transcript_clean")?,
                transcript_json: row.get("transcript_json")?,
                draft_narrative: row.get("draft_narrative")?,
                qa_thread_id: row.get("qa_thread_id")?,
                qa_status: row.get("qa_status")?,
                qa_current_question: row.get("qa_current_question")?,
                qa_last_error: row.get("qa_last_error")?,
                sync_status: row.get("sync_status")?,
                sync_attempts: row.get("sync_attempts")?,
                last_sync_at: row.get("last_sync_at")?,
                last_sync_error: row.get("last_sync_error")?,
            })
        })?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        Ok(entries)
    }

    /// Sync a single entry using either mocked or real endpoint based on settings.
    ///
    /// The sync path is determined by the `use_mocked_sync` setting:
    /// - If `true`: uses `sync_entry_mocked` (always succeeds after 100ms delay)
    /// - If `false`: uses `sync_entry_real` (makes actual HTTP POST to sync endpoint)
    ///
    /// After sync attempt (success or failed), the entry's sync status is updated and
    /// a `history-sync-updated` event is emitted for UI refresh.
    async fn sync_entry(&self, entry: &HistoryEntry) -> Result<()> {
        let use_mocked = crate::settings::get_use_mocked_sync(&self.app_handle);

        let sync_result = if use_mocked {
            self.sync_entry_mocked(entry).await
        } else {
            self.sync_entry_real(entry).await
        };

        match sync_result {
            Ok(()) => {
                self.update_sync_status(entry.id, "synced", None)?;
                info!("Successfully synced entry {}", entry.id);
                self.emit_debug_log(
                    DebugLogSeverity::Info,
                    "operational.sync",
                    format!("Successfully synced entry {}", entry.id),
                );
            }
            Err(e) => {
                let error_msg = e.to_string();
                self.update_sync_status(entry.id, "failed", Some(&error_msg))?;
                error!("Failed to sync entry {}: {}", entry.id, error_msg);
                self.emit_debug_log(
                    DebugLogSeverity::Error,
                    "operational.sync",
                    format!("Failed to sync entry {}: {}", entry.id, error_msg),
                );
            }
        }

        Ok(())
    }

    async fn sync_entry_mocked(&self, entry: &HistoryEntry) -> Result<()> {
        debug!("Mocked sync for entry {}", entry.id);

        // Simulate network delay
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        // Mocked sync always succeeds for predictable testing
        debug!("Mocked sync succeeded for entry {}", entry.id);
        Ok(())
    }

    async fn sync_entry_real(&self, entry: &HistoryEntry) -> Result<()> {
        let endpoint = crate::settings::get_sync_endpoint(&self.app_handle)
            .unwrap_or_else(|| "https://api.example.com/transcripts/sync".to_string());

        debug!("Real sync for entry {} to endpoint {}", entry.id, endpoint);

        // Prepare request payload
        let payload = serde_json::json!({
            "entry_id": entry.id,
            "created_at": chrono::DateTime::from_timestamp(entry.timestamp, 0)
                .unwrap()
                .to_rfc3339(),
            "title": entry.title,
            "file_name": entry.file_name,
            "transcription_text": entry.transcription_text,
            "post_processed_text": entry.post_processed_text,
            "post_process_prompt": entry.post_process_prompt,
            "transcript_clean": entry.transcript_clean,
            "transcript_json": entry.transcript_json,
        });

        // Make HTTP POST request
        let client = reqwest::Client::new();
        let response = client
            .post(&endpoint)
            .json(&payload)
            .timeout(tokio::time::Duration::from_secs(30))
            .send()
            .await?;

        if response.status().is_success() {
            debug!("Sync succeeded for entry {}", entry.id);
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

    fn update_sync_status(&self, entry_id: i64, status: &str, error: Option<&str>) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();

        // Get current attempts count
        let current_attempts: i64 = conn.query_row(
            "SELECT sync_attempts FROM transcription_history WHERE id = ?1",
            params![entry_id],
            |row| row.get(0),
        )?;

        let new_attempts = if status == "synced" {
            0 // Reset attempts on success
        } else {
            current_attempts + 1
        };

        conn.execute(
            "UPDATE transcription_history 
             SET sync_status = ?1, sync_attempts = ?2, last_sync_at = ?3, last_sync_error = ?4, updated_at = ?5
             WHERE id = ?6",
            params![status, new_attempts, now, error, now, entry_id],
        )?;

        // Emit event so UI can update without full reload
        if let Err(e) = self.app_handle.emit("history-sync-updated", entry_id) {
            error!("Failed to emit history-sync-updated event: {}", e);
        }

        Ok(())
    }

    fn format_timestamp_title(&self, timestamp: i64) -> String {
        if let Some(utc_datetime) = DateTime::from_timestamp(timestamp, 0) {
            // Convert UTC to local timezone
            let local_datetime = utc_datetime.with_timezone(&Local);
            local_datetime.format("%B %e, %Y - %l:%M%p").to_string()
        } else {
            format!("Recording {}", timestamp)
        }
    }

    fn format_timestamp_label(timestamp: i64) -> String {
        if let Some(utc_datetime) = DateTime::from_timestamp(timestamp, 0) {
            let local_datetime = utc_datetime.with_timezone(&Local);
            local_datetime.format("%B %-d, %Y at %H:%M").to_string()
        } else {
            format!("Recording {}", timestamp)
        }
    }

    fn emit_debug_log(&self, severity: DebugLogSeverity, tag: &str, message: String) {
        if let Some(debug_logs_manager) = self.app_handle.try_state::<Arc<DebugLogsManager>>() {
            let stage = if tag.contains("sync") {
                TelemetryStage::Sync
            } else {
                TelemetryStage::Persistence
            };
            let outcome = match severity {
                DebugLogSeverity::Error => TelemetryOutcome::Error,
                DebugLogSeverity::Warn => TelemetryOutcome::Cancelled,
                DebugLogSeverity::Info => TelemetryOutcome::Success,
                DebugLogSeverity::Debug => TelemetryOutcome::Progress,
            };

            let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                level: severity,
                event: "history.lifecycle".to_string(),
                stage,
                outcome,
                tag: tag.to_string(),
                message,
                source: Some("history.manager".to_string()),
                context: None,
                session_id: None,
                entity_ids: None,
                duration_ms: None,
                error: None,
                safe_context: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};

    fn setup_conn() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        conn.execute_batch(
            "CREATE TABLE transcription_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                file_name TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                record_state TEXT NOT NULL DEFAULT 'active',
                archived_at INTEGER,
                pass_on_at INTEGER,
                pass_on_officer_name TEXT,
                pass_on_narrative TEXT,
                pass_on_final_version_id TEXT,
                saved BOOLEAN NOT NULL DEFAULT 0,
                title TEXT NOT NULL,
                transcription_text TEXT NOT NULL,
                post_processed_text TEXT,
                post_process_prompt TEXT,
                transcript_clean TEXT,
                transcript_json TEXT,
                sync_status TEXT NOT NULL DEFAULT 'pending',
                sync_attempts INTEGER NOT NULL DEFAULT 0,
                last_sync_at INTEGER,
                last_sync_error TEXT
            );
            CREATE TABLE qa_threads (
                id TEXT PRIMARY KEY,
                transcript_id INTEGER NOT NULL,
                status TEXT NOT NULL,
                step_index INTEGER NOT NULL,
                current_question TEXT,
                draft_narrative TEXT,
                last_error TEXT,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );",
        )
        .expect("create transcription_history table");
        conn
    }

    fn insert_entry(conn: &Connection, timestamp: i64, text: &str, post_processed: Option<&str>) {
        conn.execute(
            "INSERT INTO transcription_history (file_name, timestamp, updated_at, record_state, archived_at, pass_on_at, pass_on_officer_name, pass_on_narrative, pass_on_final_version_id, saved, title, transcription_text, post_processed_text, post_process_prompt, transcript_clean, transcript_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                format!("bp-{}.wav", timestamp),
                timestamp,
                timestamp,
                "active",
                Option::<i64>::None,
                Option::<i64>::None,
                Option::<String>::None,
                Option::<String>::None,
                Option::<String>::None,
                false,
                format!("Recording {}", timestamp),
                text,
                post_processed,
                Option::<String>::None,
                Option::<String>::None,
                Option::<String>::None
            ],
        )
        .expect("insert history entry");
    }

    #[test]
    fn get_latest_entry_returns_none_when_empty() {
        let conn = setup_conn();
        let entry = HistoryManager::get_latest_entry_with_conn(&conn).expect("fetch latest entry");
        assert!(entry.is_none());
    }

    #[test]
    fn schema_includes_archive_and_updated_columns() {
        let conn = setup_conn();

        let mut stmt = conn
            .prepare("PRAGMA table_info(transcription_history)")
            .expect("prepare table info query");
        let mut rows = stmt.query([]).expect("query table info");

        let mut has_updated_at = false;
        let mut has_archived_at = false;
        let mut has_record_state = false;
        let mut has_pass_on_at = false;

        while let Some(row) = rows.next().expect("iterate table info") {
            let column_name: String = row.get(1).expect("column name");
            if column_name == "updated_at" {
                has_updated_at = true;
            }
            if column_name == "archived_at" {
                has_archived_at = true;
            }
            if column_name == "record_state" {
                has_record_state = true;
            }
            if column_name == "pass_on_at" {
                has_pass_on_at = true;
            }
        }

        assert!(has_updated_at, "expected updated_at column to exist");
        assert!(has_archived_at, "expected archived_at column to exist");
        assert!(has_record_state, "expected record_state column to exist");
        assert!(has_pass_on_at, "expected pass_on_at column to exist");
    }

    #[test]
    fn get_latest_entry_returns_newest_entry() {
        let conn = setup_conn();
        insert_entry(&conn, 100, "first", None);
        insert_entry(&conn, 200, "second", Some("processed"));

        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");

        assert_eq!(entry.timestamp, 200);
        assert_eq!(entry.transcription_text, "second");
        assert_eq!(entry.post_processed_text.as_deref(), Some("processed"));
        assert_eq!(entry.sync_status, "pending");
        assert_eq!(entry.sync_attempts, 0);
        assert!(entry.last_sync_at.is_none());
        assert!(entry.last_sync_error.is_none());
    }

    #[test]
    fn default_sync_fields_are_set_on_insert() {
        let conn = setup_conn();
        insert_entry(&conn, 300, "third", None);

        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");

        assert_eq!(entry.sync_status, "pending");
        assert_eq!(entry.sync_attempts, 0);
        assert!(entry.last_sync_at.is_none());
        assert!(entry.last_sync_error.is_none());
    }

    #[test]
    fn sync_status_updates_on_success() {
        let conn = setup_conn();
        insert_entry(&conn, 400, "test sync success", None);

        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");
        let entry_id = entry.id;

        // Simulate successful sync
        conn.execute(
            "UPDATE transcription_history 
             SET sync_status = ?1, sync_attempts = ?2, last_sync_at = ?3, last_sync_error = ?4
             WHERE id = ?5",
            params![
                "synced",
                0,
                1234567890_i64,
                Option::<String>::None,
                entry_id
            ],
        )
        .expect("update sync status");

        let updated_entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");

        assert_eq!(updated_entry.sync_status, "synced");
        assert_eq!(updated_entry.sync_attempts, 0);
        assert_eq!(updated_entry.last_sync_at, Some(1234567890));
        assert!(updated_entry.last_sync_error.is_none());
    }

    #[test]
    fn sync_status_updates_on_failure() {
        let conn = setup_conn();
        insert_entry(&conn, 500, "test sync failure", None);

        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");
        let entry_id = entry.id;

        // Simulate failed sync
        let error_msg = "Network error";
        conn.execute(
            "UPDATE transcription_history 
             SET sync_status = ?1, sync_attempts = ?2, last_sync_at = ?3, last_sync_error = ?4
             WHERE id = ?5",
            params!["failed", 1, 1234567890_i64, Some(error_msg), entry_id],
        )
        .expect("update sync status");

        let updated_entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");

        assert_eq!(updated_entry.sync_status, "failed");
        assert_eq!(updated_entry.sync_attempts, 1);
        assert_eq!(updated_entry.last_sync_at, Some(1234567890));
        assert_eq!(updated_entry.last_sync_error, Some(error_msg.to_string()));
    }

    #[test]
    fn sync_attempts_increment_on_repeated_failures() {
        let conn = setup_conn();
        insert_entry(&conn, 600, "test repeated failures", None);

        let entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");
        let entry_id = entry.id;

        // First failure
        conn.execute(
            "UPDATE transcription_history 
             SET sync_status = ?1, sync_attempts = ?2
             WHERE id = ?3",
            params!["failed", 1, entry_id],
        )
        .expect("update sync status");

        // Second failure
        conn.execute(
            "UPDATE transcription_history 
             SET sync_status = ?1, sync_attempts = ?2
             WHERE id = ?3",
            params!["failed", 2, entry_id],
        )
        .expect("update sync status");

        let updated_entry = HistoryManager::get_latest_entry_with_conn(&conn)
            .expect("fetch latest entry")
            .expect("entry exists");

        assert_eq!(updated_entry.sync_status, "failed");
        assert_eq!(updated_entry.sync_attempts, 2);
    }

    #[test]
    fn needs_attention_detects_needs_answer_status() {
        let conn = setup_conn();
        insert_entry(&conn, 700, "needs answer", None);

        conn.execute(
            "INSERT INTO qa_threads (id, transcript_id, status, step_index, current_question, draft_narrative, last_error, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                "thread-1",
                1,
                "needs_answer",
                0,
                "What happened?",
                Option::<String>::None,
                Option::<String>::None,
                123_i64,
                123_i64
            ],
        )
        .expect("insert qa thread");

        let entry = HistoryManager::get_first_needs_attention_entry_with_conn(&conn)
            .expect("query needs attention")
            .expect("entry exists");

        assert_eq!(entry.id, 1);
    }

    #[test]
    fn needs_attention_detects_unanswered_pending_even_if_status_stale() {
        let conn = setup_conn();
        insert_entry(&conn, 800, "stale status", None);

        conn.execute(
            "INSERT INTO qa_threads (id, transcript_id, status, step_index, current_question, draft_narrative, last_error, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                "thread-2",
                1,
                "captured",
                0,
                Option::<String>::None,
                Option::<String>::None,
                Option::<String>::None,
                123_i64,
                123_i64
            ],
        )
        .expect("insert qa thread");

        conn.execute(
            "INSERT INTO qa_pending_questions (thread_id, field, question, status, order_index, created_at, answered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                "thread-2",
                "context",
                "Please clarify sequence.",
                "unanswered",
                0_i64,
                123_i64,
                Option::<i64>::None
            ],
        )
        .expect("insert unanswered pending question");

        let entry = HistoryManager::get_first_needs_attention_entry_with_conn(&conn)
            .expect("query needs attention")
            .expect("entry exists");

        assert_eq!(entry.id, 1);
    }

    #[test]
    fn needs_attention_ignores_threads_without_question() {
        let conn = setup_conn();
        insert_entry(&conn, 900, "no question", None);

        conn.execute(
            "INSERT INTO qa_threads (id, transcript_id, status, step_index, current_question, draft_narrative, last_error, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                "thread-3",
                1,
                "captured",
                0,
                Option::<String>::None,
                Option::<String>::None,
                Option::<String>::None,
                123_i64,
                123_i64
            ],
        )
        .expect("insert qa thread");

        conn.execute(
            "INSERT INTO qa_pending_questions (thread_id, field, question, status, order_index, created_at, answered_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                "thread-3",
                "context",
                "Already answered",
                "answered",
                0_i64,
                123_i64,
                Some(124_i64)
            ],
        )
        .expect("insert answered pending question");

        let entry = HistoryManager::get_first_needs_attention_entry_with_conn(&conn)
            .expect("query needs attention");

        assert!(entry.is_none());
    }

    #[test]
    fn archive_entry_is_idempotent_and_missing_id_errors() {
        let conn = setup_conn();
        insert_entry(&conn, 1000, "archive me", None);

        let changed = HistoryManager::archive_entry_with_conn(&conn, 1).expect("first archive");
        assert!(changed);

        let changed_again =
            HistoryManager::archive_entry_with_conn(&conn, 1).expect("second archive");
        assert!(!changed_again);

        let archived_at: Option<i64> = conn
            .query_row(
                "SELECT archived_at FROM transcription_history WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("fetch archived_at");
        assert!(archived_at.is_some());

        let missing = HistoryManager::archive_entry_with_conn(&conn, 999);
        assert!(missing.is_err());
    }

    #[test]
    fn unarchive_entry_is_idempotent_and_missing_id_errors() {
        let conn = setup_conn();
        insert_entry(&conn, 1100, "unarchive me", None);
        HistoryManager::archive_entry_with_conn(&conn, 1).expect("archive entry");

        let changed = HistoryManager::unarchive_entry_with_conn(&conn, 1).expect("first unarchive");
        assert!(changed);

        let changed_again =
            HistoryManager::unarchive_entry_with_conn(&conn, 1).expect("second unarchive");
        assert!(!changed_again);

        let archived_at: Option<i64> = conn
            .query_row(
                "SELECT archived_at FROM transcription_history WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("fetch archived_at");
        assert!(archived_at.is_none());

        let missing = HistoryManager::unarchive_entry_with_conn(&conn, 999);
        assert!(missing.is_err());
    }

    #[test]
    fn list_archived_entries_supports_sort_search_and_paging() {
        let conn = setup_conn();
        insert_entry(&conn, 100, "Alpha", Some("Processed Alpha"));
        insert_entry(&conn, 200, "beta", Some("Processed beta"));
        insert_entry(&conn, 300, "Gamma", Some("Processed Gamma"));

        conn.execute(
            "UPDATE transcription_history SET archived_at = 1000, updated_at = 500 WHERE id = 1",
            [],
        )
        .expect("archive row 1");
        conn.execute(
            "UPDATE transcription_history SET archived_at = 1000, updated_at = 700 WHERE id = 2",
            [],
        )
        .expect("archive row 2");
        conn.execute(
            "UPDATE transcription_history SET archived_at = 900, updated_at = 900 WHERE id = 3",
            [],
        )
        .expect("archive row 3");

        let query = ArchivedListQuery {
            limit: Some(2),
            offset: 0,
            query: None,
            date_from: None,
            date_to: None,
        };

        let (page_one, has_next) =
            HistoryManager::list_archived_entries_with_conn(&conn, query).expect("query page one");
        assert_eq!(page_one.len(), 2);
        assert!(has_next);
        assert_eq!(page_one[0].id, 3);
        assert_eq!(page_one[1].id, 2);

        let page_two_query = ArchivedListQuery {
            limit: Some(2),
            offset: 2,
            query: None,
            date_from: None,
            date_to: None,
        };
        let (page_two, has_next_two) =
            HistoryManager::list_archived_entries_with_conn(&conn, page_two_query)
                .expect("query page two");
        assert_eq!(page_two.len(), 1);
        assert!(!has_next_two);
        assert_eq!(page_two[0].id, 1);

        let search_query = ArchivedListQuery {
            limit: Some(50),
            offset: 0,
            query: Some("Alpha".to_string()),
            date_from: None,
            date_to: None,
        };
        let (search_results, _) =
            HistoryManager::list_archived_entries_with_conn(&conn, search_query)
                .expect("query with search");
        assert_eq!(search_results.len(), 1);
        assert_eq!(search_results[0].id, 1);

        let case_sensitive_query = ArchivedListQuery {
            limit: Some(50),
            offset: 0,
            query: Some("alpha".to_string()),
            date_from: None,
            date_to: None,
        };
        let (case_sensitive_results, _) =
            HistoryManager::list_archived_entries_with_conn(&conn, case_sensitive_query)
                .expect("query case-sensitive search");
        assert!(case_sensitive_results.is_empty());
    }

    #[test]
    fn pass_on_entry_flow_moves_between_lists() {
        let conn = setup_conn();
        insert_entry(&conn, 1200, "pass on me", None);

        let changed = HistoryManager::mark_entry_passed_on_with_conn(
            &conn,
            1,
            "Officer Jane Doe",
            "Full pass-on narrative",
            "final-v1",
        )
        .expect("mark passed on");
        assert!(changed);

        let list_query = ArchivedListQuery {
            limit: Some(50),
            offset: 0,
            query: None,
            date_from: None,
            date_to: None,
        };

        let (pass_ons, has_next) =
            HistoryManager::list_pass_on_entries_with_conn(&conn, list_query)
                .expect("list pass-ons");
        assert!(!has_next);
        assert_eq!(pass_ons.len(), 1);
        assert_eq!(pass_ons[0].id, 1);
        assert_eq!(pass_ons[0].officer_name, "Officer Jane Doe");
        assert_eq!(pass_ons[0].narrative, "Full pass-on narrative");

        let retracted =
            HistoryManager::retract_pass_on_entry_with_conn(&conn, 1).expect("retract pass-on");
        assert!(retracted);

        let state: String = conn
            .query_row(
                "SELECT record_state FROM transcription_history WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("read record_state");
        assert_eq!(state, "active");

        let pass_on_at: Option<i64> = conn
            .query_row(
                "SELECT pass_on_at FROM transcription_history WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("read pass_on_at");
        assert!(pass_on_at.is_none());
    }
}
