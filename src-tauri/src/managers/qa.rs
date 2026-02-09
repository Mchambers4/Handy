use anyhow::Result;
use chrono::{TimeZone, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QaThreadStatus {
    Captured,
    NeedsAnswer,
    ReadyForFinal,
    DraftReady,
    Error,
}

impl QaThreadStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            QaThreadStatus::Captured => "captured",
            QaThreadStatus::NeedsAnswer => "needs_answer",
            QaThreadStatus::ReadyForFinal => "ready_for_final",
            QaThreadStatus::DraftReady => "draft_ready",
            QaThreadStatus::Error => "error",
        }
    }
}

impl TryFrom<&str> for QaThreadStatus {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self> {
        match value {
            "captured" => Ok(QaThreadStatus::Captured),
            "needs_answer" => Ok(QaThreadStatus::NeedsAnswer),
            "ready_for_final" => Ok(QaThreadStatus::ReadyForFinal),
            "draft_ready" => Ok(QaThreadStatus::DraftReady),
            "error" => Ok(QaThreadStatus::Error),
            _ => Err(anyhow::anyhow!("Unknown thread status: {}", value)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct QaThreadSummary {
    pub thread_id: String,
    pub transcript_id: i64,
    pub title: String,
    pub status: QaThreadStatus,
    pub step_index: i64,
    pub current_question: Option<String>,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct QaEntry {
    pub thread_id: String,
    pub step_index: i64,
    pub question: String,
    pub answer: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct QaThreadDetail {
    pub thread_id: String,
    pub transcript_id: i64,
    pub status: QaThreadStatus,
    pub step_index: i64,
    pub current_question: Option<String>,
    pub draft_narrative: Option<String>,
    pub last_error: Option<String>,
    pub qa_entries: Vec<QaEntry>,
}

#[derive(Clone, Debug)]
pub struct QaThreadRecord {
    pub thread_id: String,
    pub transcript_id: i64,
    pub status: QaThreadStatus,
    pub step_index: i64,
    pub current_question: Option<String>,
}

pub struct QAManager {
    app_handle: Option<AppHandle>,
    db_path: PathBuf,
}

pub struct QaAnswerState {
    active_thread_id: Mutex<Option<String>>,
}

impl QaAnswerState {
    pub fn new() -> Self {
        Self {
            active_thread_id: Mutex::new(None),
        }
    }

    pub fn set_active(&self, thread_id: String) {
        if let Ok(mut state) = self.active_thread_id.lock() {
            *state = Some(thread_id);
        }
    }

    pub fn take_active(&self) -> Option<String> {
        self.active_thread_id
            .lock()
            .ok()
            .and_then(|mut state| state.take())
    }

    pub fn clear_active(&self) {
        if let Ok(mut state) = self.active_thread_id.lock() {
            *state = None;
        }
    }
}

impl QAManager {
    pub fn new(app_handle: &AppHandle) -> Result<Self> {
        let app_data_dir = app_handle.path().app_data_dir()?;
        let db_path = app_data_dir.join("history.db");

        Ok(Self {
            app_handle: Some(app_handle.clone()),
            db_path,
        })
    }

    #[cfg(test)]
    pub fn new_with_db_path(db_path: PathBuf) -> Self {
        Self {
            app_handle: None,
            db_path,
        }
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

    fn emit_thread_updated(&self, thread_id: &str) {
        if let Some(app_handle) = &self.app_handle {
            if let Err(e) = app_handle.emit("qa-thread-updated", thread_id) {
                log::error!("Failed to emit qa-thread-updated: {}", e);
            }
        }
    }

    fn emit_history_updated(&self) {
        if let Some(app_handle) = &self.app_handle {
            if let Err(e) = app_handle.emit("history-updated", ()) {
                log::error!("Failed to emit history-updated: {}", e);
            }
        }
    }

    pub fn format_qa_append_block(question: &str, answer: &str) -> String {
        format!("---\nQ: {}\nA: {}\n---", question.trim(), answer.trim())
    }

    pub fn create_or_get_thread(&self, transcript_id: i64) -> Result<String> {
        if let Some(thread_id) = self.get_thread_id_by_transcript(transcript_id)? {
            return Ok(thread_id);
        }

        let thread_id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO qa_threads (id, transcript_id, status, step_index, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                thread_id,
                transcript_id,
                QaThreadStatus::Captured.as_str(),
                0,
                now,
                now
            ],
        )?;

        self.emit_thread_updated(&thread_id);
        self.emit_history_updated();

        Ok(thread_id)
    }

    pub fn get_thread_id_by_transcript(&self, transcript_id: i64) -> Result<Option<String>> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT id FROM qa_threads WHERE transcript_id = ?1",
            params![transcript_id],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn get_thread_by_transcript(&self, transcript_id: i64) -> Result<Option<QaThreadRecord>> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT id, transcript_id, status, step_index, current_question
             FROM qa_threads WHERE transcript_id = ?1",
            params![transcript_id],
            |row| {
                let status_raw: String = row.get("status")?;
                Ok(QaThreadRecord {
                    thread_id: row.get("id")?,
                    transcript_id: row.get("transcript_id")?,
                    status: QaThreadStatus::try_from(status_raw.as_str()).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            0,
                            rusqlite::types::Type::Text,
                            e.into(),
                        )
                    })?,
                    step_index: row.get("step_index")?,
                    current_question: row.get("current_question")?,
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn update_thread_question(
        &self,
        thread_id: &str,
        status: QaThreadStatus,
        step_index: i64,
        current_question: Option<String>,
        last_error: Option<String>,
    ) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE qa_threads
             SET status = ?1, step_index = ?2, current_question = ?3, last_error = ?4, updated_at = ?5
             WHERE id = ?6",
            params![
                status.as_str(),
                step_index,
                current_question,
                last_error,
                now,
                thread_id
            ],
        )?;

        self.emit_thread_updated(thread_id);
        self.emit_history_updated();

        Ok(())
    }

    pub fn list_threads(&self) -> Result<Vec<QaThreadSummary>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT t.id as thread_id, t.transcript_id, h.title, t.status, t.step_index, t.current_question, t.updated_at
             FROM qa_threads t
             JOIN transcription_history h ON h.id = t.transcript_id
             ORDER BY t.updated_at DESC",
        )?;

        let rows = stmt.query_map([], |row| {
            let status_raw: String = row.get("status")?;
            Ok(QaThreadSummary {
                thread_id: row.get("thread_id")?,
                transcript_id: row.get("transcript_id")?,
                title: row.get("title")?,
                status: QaThreadStatus::try_from(status_raw.as_str()).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        e.into(),
                    )
                })?,
                step_index: row.get("step_index")?,
                current_question: row.get("current_question")?,
                updated_at: Self::timestamp_to_string(row.get::<_, i64>("updated_at")?),
            })
        })?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        Ok(entries)
    }

    pub fn get_thread_detail(&self, thread_id: &str) -> Result<Option<QaThreadDetail>> {
        let conn = self.get_connection()?;
        let thread = conn
            .query_row(
                "SELECT id, transcript_id, status, step_index, current_question, draft_narrative, last_error
                 FROM qa_threads WHERE id = ?1",
                params![thread_id],
                |row| {
                    let status_raw: String = row.get("status")?;
                    Ok(QaThreadDetail {
                        thread_id: row.get("id")?,
                        transcript_id: row.get("transcript_id")?,
                        status: QaThreadStatus::try_from(status_raw.as_str()).map_err(|e| {
                            rusqlite::Error::FromSqlConversionFailure(
                                0,
                                rusqlite::types::Type::Text,
                                e.into(),
                            )
                        })?,
                        step_index: row.get("step_index")?,
                        current_question: row.get("current_question")?,
                        draft_narrative: row.get("draft_narrative")?,
                        last_error: row.get("last_error")?,
                        qa_entries: Vec::new(),
                    })
                },
            )
            .optional()?;

        let mut thread = match thread {
            Some(thread) => thread,
            None => return Ok(None),
        };

        let mut stmt = conn.prepare(
            "SELECT thread_id, step_index, question, answer, created_at
             FROM qa_entries WHERE thread_id = ?1 ORDER BY step_index ASC",
        )?;
        let rows = stmt.query_map(params![thread_id], |row| {
            Ok(QaEntry {
                thread_id: row.get("thread_id")?,
                step_index: row.get("step_index")?,
                question: row.get("question")?,
                answer: row.get("answer")?,
                created_at: Self::timestamp_to_string(row.get::<_, i64>("created_at")?),
            })
        })?;

        let mut qa_entries = Vec::new();
        for row in rows {
            qa_entries.push(row?);
        }
        thread.qa_entries = qa_entries;

        Ok(Some(thread))
    }

    pub fn get_thread_record(&self, thread_id: &str) -> Result<Option<QaThreadRecord>> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT id, transcript_id, status, step_index, current_question
             FROM qa_threads WHERE id = ?1",
            params![thread_id],
            |row| {
                let status_raw: String = row.get("status")?;
                Ok(QaThreadRecord {
                    thread_id: row.get("id")?,
                    transcript_id: row.get("transcript_id")?,
                    status: QaThreadStatus::try_from(status_raw.as_str()).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            0,
                            rusqlite::types::Type::Text,
                            e.into(),
                        )
                    })?,
                    step_index: row.get("step_index")?,
                    current_question: row.get("current_question")?,
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn list_entries_for_thread(&self, thread_id: &str) -> Result<Vec<QaEntry>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT thread_id, step_index, question, answer, created_at
             FROM qa_entries WHERE thread_id = ?1 ORDER BY step_index ASC",
        )?;
        let rows = stmt.query_map(params![thread_id], |row| {
            Ok(QaEntry {
                thread_id: row.get("thread_id")?,
                step_index: row.get("step_index")?,
                question: row.get("question")?,
                answer: row.get("answer")?,
                created_at: Self::timestamp_to_string(row.get::<_, i64>("created_at")?),
            })
        })?;

        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }

        Ok(entries)
    }

    pub fn insert_qa_entry(
        &self,
        thread_id: &str,
        step_index: i64,
        question: &str,
        answer: &str,
    ) -> Result<bool> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        let result = conn.execute(
            "INSERT INTO qa_entries (thread_id, step_index, question, answer, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![thread_id, step_index, question, answer, now],
        );

        match result {
            Ok(_) => {
                self.emit_thread_updated(thread_id);
                self.emit_history_updated();
                Ok(true)
            }
            Err(err) => match err {
                rusqlite::Error::SqliteFailure(ref code, _)
                    if code.code == rusqlite::ErrorCode::ConstraintViolation =>
                {
                    Ok(false)
                }
                _ => Err(err.into()),
            },
        }
    }

    pub fn append_to_transcript(&self, transcript_id: i64, block: &str) -> Result<()> {
        let conn = self.get_connection()?;
        let current_text: String = conn.query_row(
            "SELECT transcription_text FROM transcription_history WHERE id = ?1",
            params![transcript_id],
            |row| row.get(0),
        )?;

        let mut next_text = current_text.trim_end().to_string();
        if !next_text.is_empty() {
            next_text.push_str("\n\n");
        }
        next_text.push_str(block);

        conn.execute(
            "UPDATE transcription_history SET transcription_text = ?1 WHERE id = ?2",
            params![next_text, transcript_id],
        )?;

        self.emit_history_updated();

        Ok(())
    }

    pub fn set_transcript_text(&self, transcript_id: i64, text: &str) -> Result<()> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE transcription_history SET transcription_text = ?1 WHERE id = ?2",
            params![text, transcript_id],
        )?;

        self.emit_history_updated();

        Ok(())
    }

    pub fn update_qa_entry_answer(
        &self,
        thread_id: &str,
        step_index: i64,
        answer: &str,
    ) -> Result<()> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE qa_entries SET answer = ?1 WHERE thread_id = ?2 AND step_index = ?3",
            params![answer, thread_id, step_index],
        )?;

        self.emit_thread_updated(thread_id);
        self.emit_history_updated();

        Ok(())
    }

    pub fn replace_transcript_block(
        &self,
        transcript_id: i64,
        old_block: &str,
        new_block: &str,
    ) -> Result<()> {
        let conn = self.get_connection()?;
        let current_text: String = conn.query_row(
            "SELECT transcription_text FROM transcription_history WHERE id = ?1",
            params![transcript_id],
            |row| row.get(0),
        )?;

        let mut next_text = current_text;
        if let Some(index) = next_text.rfind(old_block) {
            let end = index + old_block.len();
            next_text.replace_range(index..end, new_block);
        } else {
            if !next_text.trim_end().is_empty() {
                next_text.push_str("\n\n");
            }
            next_text.push_str(new_block);
        }

        conn.execute(
            "UPDATE transcription_history SET transcription_text = ?1 WHERE id = ?2",
            params![next_text, transcript_id],
        )?;

        self.emit_history_updated();

        Ok(())
    }

    pub fn get_transcript_text(&self, transcript_id: i64) -> Result<String> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT transcription_text FROM transcription_history WHERE id = ?1",
            params![transcript_id],
            |row| row.get(0),
        )
        .map_err(Into::into)
    }

    pub fn set_draft_narrative(&self, thread_id: &str, narrative: String) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE qa_threads
             SET status = ?1, draft_narrative = ?2, updated_at = ?3
             WHERE id = ?4",
            params![
                QaThreadStatus::DraftReady.as_str(),
                narrative,
                now,
                thread_id
            ],
        )?;

        self.emit_thread_updated(thread_id);
        self.emit_history_updated();

        Ok(())
    }
}
