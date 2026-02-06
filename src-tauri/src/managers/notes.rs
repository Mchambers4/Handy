use anyhow::Result;
use chrono::{TimeZone, Utc};
use log::{debug, error, info};
use rusqlite::{params, Connection, OptionalExtension};
use rusqlite_migration::{Migrations, M};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

static MIGRATIONS: &[M] = &[M::up(
    "CREATE TABLE IF NOT EXISTS notes (
        id TEXT PRIMARY KEY,
        title TEXT,
        body TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    );",
)];

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct Note {
    pub id: String,
    pub title: Option<String>,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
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

        Ok(Note {
            id: row.get("id")?,
            title: row.get("title")?,
            body: row.get("body")?,
            created_at: Self::timestamp_to_string(created_at),
            updated_at: Self::timestamp_to_string(updated_at),
            deleted_at: deleted_at.map(Self::timestamp_to_string),
        })
    }

    pub async fn create_note(&self, body: String, title: Option<String>) -> Result<Note> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        let note_id = Uuid::new_v4().to_string();

        conn.execute(
            "INSERT INTO notes (id, title, body, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![note_id, title, body, now, now],
        )?;

        let note = Note {
            id: note_id,
            title,
            body,
            created_at: Self::timestamp_to_string(now),
            updated_at: Self::timestamp_to_string(now),
            deleted_at: None,
        };

        if let Err(e) = self.app_handle.emit("notes-updated", ()) {
            error!("Failed to emit notes-updated event: {}", e);
        }

        Ok(note)
    }

    pub async fn list_notes(&self) -> Result<Vec<Note>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, body, created_at, updated_at, deleted_at FROM notes WHERE deleted_at IS NULL ORDER BY updated_at DESC",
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
            "SELECT id, title, body, created_at, updated_at, deleted_at FROM notes WHERE id = ?1",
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
            "UPDATE notes SET title = ?1, body = ?2, updated_at = ?3 WHERE id = ?4 AND deleted_at IS NULL",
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
}
