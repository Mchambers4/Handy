use anyhow::Result;
use chrono::{TimeZone, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::local_llm::LlmQuestionItem;
use crate::managers::debug_logs::{
    DebugLogSeverity, DebugLogsManager, TelemetryEntityIds, TelemetryEventInput, TelemetryOutcome,
    TelemetryStage,
};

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

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QaPendingQuestionStatus {
    Unanswered,
    Answered,
}

impl QaPendingQuestionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            QaPendingQuestionStatus::Unanswered => "unanswered",
            QaPendingQuestionStatus::Answered => "answered",
        }
    }
}

impl TryFrom<&str> for QaPendingQuestionStatus {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self> {
        match value {
            "unanswered" => Ok(QaPendingQuestionStatus::Unanswered),
            "answered" => Ok(QaPendingQuestionStatus::Answered),
            _ => Err(anyhow::anyhow!(
                "Unknown pending question status: {}",
                value
            )),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct QaPendingQuestion {
    pub id: i64,
    pub thread_id: String,
    pub field: String,
    pub question: String,
    pub status: QaPendingQuestionStatus,
    pub order_index: i64,
    pub created_at: String,
    pub answered_at: Option<String>,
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
    pub pending_questions: Vec<QaPendingQuestion>,
}

#[derive(Clone, Debug)]
pub struct QaThreadRecord {
    pub thread_id: String,
    pub transcript_id: i64,
    pub status: QaThreadStatus,
    pub step_index: i64,
}

pub struct QAManager {
    app_handle: Option<AppHandle>,
    db_path: PathBuf,
}

pub struct QaAnswerState {
    active_thread_id: Mutex<Option<String>>,
    thread_audio_modes: Mutex<HashMap<String, QaSessionAudioMode>>,
}

pub struct ActiveThreadState {
    active_thread_id: Mutex<Option<String>>,
}

impl QaAnswerState {
    pub fn new() -> Self {
        Self {
            active_thread_id: Mutex::new(None),
            thread_audio_modes: Mutex::new(HashMap::new()),
        }
    }

    pub fn set_active(&self, thread_id: String) {
        if let Ok(mut state) = self.active_thread_id.lock() {
            *state = Some(thread_id);
        }
    }

    pub fn get_active(&self) -> Option<String> {
        self.active_thread_id
            .lock()
            .ok()
            .and_then(|state| state.clone())
    }

    pub fn clear_active(&self) {
        if let Ok(mut state) = self.active_thread_id.lock() {
            *state = None;
        }
    }

    pub fn set_audio_mode(&self, thread_id: &str, mode: QaSessionAudioMode) {
        if let Ok(mut state) = self.thread_audio_modes.lock() {
            state.insert(thread_id.to_string(), mode);
        }
    }

    pub fn initialize_audio_mode(&self, thread_id: &str, mode: QaSessionAudioMode) {
        if let Ok(mut state) = self.thread_audio_modes.lock() {
            state.entry(thread_id.to_string()).or_insert(mode);
        }
    }

    pub fn get_audio_mode(&self, thread_id: &str) -> Option<QaSessionAudioMode> {
        self.thread_audio_modes
            .lock()
            .ok()
            .and_then(|state| state.get(thread_id).cloned())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn clear_audio_mode(&self, thread_id: &str) {
        if let Ok(mut state) = self.thread_audio_modes.lock() {
            state.remove(thread_id);
        }
    }

    pub fn should_autoplay_current_question(
        &self,
        thread_id: &str,
        current_question: Option<&str>,
    ) -> bool {
        self.get_audio_mode(thread_id) == Some(QaSessionAudioMode::HotkeyEnabled)
            && current_question.is_some_and(|question| !question.trim().is_empty())
    }

    pub fn should_autoplay_next_question(
        &self,
        thread_id: &str,
        next_question: Option<&str>,
    ) -> bool {
        self.should_autoplay_current_question(thread_id, next_question)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QaSessionAudioMode {
    HotkeyEnabled,
    UiDisabled,
}

impl ActiveThreadState {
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

    pub fn get_active(&self) -> Option<String> {
        self.active_thread_id
            .lock()
            .ok()
            .and_then(|state| state.clone())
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

    fn emit_qa_telemetry(&self, thread_id: Option<&str>, outcome: TelemetryOutcome, message: &str) {
        let Some(app_handle) = &self.app_handle else {
            return;
        };

        if let Some(debug_logs_manager) = app_handle.try_state::<std::sync::Arc<DebugLogsManager>>()
        {
            let entity_ids = thread_id.map(|id| TelemetryEntityIds {
                history_entry_id: None,
                qa_thread_id: Some(id.to_string()),
                note_id: None,
                download_id: None,
            });

            let _ = debug_logs_manager.push_telemetry_event(TelemetryEventInput {
                level: if matches!(outcome, TelemetryOutcome::Error) {
                    DebugLogSeverity::Error
                } else {
                    DebugLogSeverity::Info
                },
                event: "qa.thread".to_string(),
                stage: TelemetryStage::PostProcess,
                outcome,
                tag: "feature.history".to_string(),
                message: message.to_string(),
                source: Some("qa.manager".to_string()),
                context: None,
                session_id: thread_id.map(|value| value.to_string()),
                entity_ids,
                duration_ms: None,
                error: None,
                safe_context: None,
            });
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
        self.emit_qa_telemetry(
            Some(&thread_id),
            TelemetryOutcome::Started,
            "QA thread created",
        );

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
            "SELECT id, transcript_id, status, step_index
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
        self.emit_qa_telemetry(
            Some(thread_id),
            TelemetryOutcome::Progress,
            "QA thread status updated",
        );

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
                        pending_questions: Vec::new(),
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

        thread.pending_questions = self.list_pending_questions(thread_id)?;

        Ok(Some(thread))
    }

    pub fn list_pending_questions(&self, thread_id: &str) -> Result<Vec<QaPendingQuestion>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT id, thread_id, field, question,
                    COALESCE(status, 'unanswered') as status,
                    COALESCE(order_index, 0) as order_index,
                    created_at, answered_at
             FROM qa_pending_questions
             WHERE thread_id = ?1
             ORDER BY COALESCE(order_index, 0) ASC",
        )?;
        let rows = stmt.query_map(params![thread_id], |row| {
            let status_raw: String = row.get("status")?;
            Ok(QaPendingQuestion {
                id: row.get("id")?,
                thread_id: row.get("thread_id")?,
                field: row.get("field")?,
                question: row.get("question")?,
                status: QaPendingQuestionStatus::try_from(status_raw.as_str()).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        e.into(),
                    )
                })?,
                order_index: row.get("order_index")?,
                created_at: Self::timestamp_to_string(row.get::<_, i64>("created_at")?),
                answered_at: row
                    .get::<_, Option<i64>>("answered_at")?
                    .map(Self::timestamp_to_string),
            })
        })?;

        let mut questions = Vec::new();
        for row in rows {
            questions.push(row?);
        }

        Ok(questions)
    }

    pub fn next_unanswered_question(&self, thread_id: &str) -> Result<Option<QaPendingQuestion>> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT id, thread_id, field, question,
                    COALESCE(status, 'unanswered') as status,
                    COALESCE(order_index, 0) as order_index,
                    created_at, answered_at
             FROM qa_pending_questions
             WHERE thread_id = ?1 AND (status = 'unanswered' OR status IS NULL)
             ORDER BY COALESCE(order_index, 0) ASC LIMIT 1",
            params![thread_id],
            |row| {
                let status_raw: String = row.get("status")?;
                Ok(QaPendingQuestion {
                    id: row.get("id")?,
                    thread_id: row.get("thread_id")?,
                    field: row.get("field")?,
                    question: row.get("question")?,
                    status: QaPendingQuestionStatus::try_from(status_raw.as_str()).map_err(
                        |e| {
                            rusqlite::Error::FromSqlConversionFailure(
                                0,
                                rusqlite::types::Type::Text,
                                e.into(),
                            )
                        },
                    )?,
                    order_index: row.get("order_index")?,
                    created_at: Self::timestamp_to_string(row.get::<_, i64>("created_at")?),
                    answered_at: row
                        .get::<_, Option<i64>>("answered_at")?
                        .map(Self::timestamp_to_string),
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn clear_pending_questions(&self, thread_id: &str) -> Result<()> {
        let conn = self.get_connection()?;
        conn.execute(
            "DELETE FROM qa_pending_questions WHERE thread_id = ?1",
            params![thread_id],
        )?;
        self.emit_thread_updated(thread_id);
        self.emit_history_updated();
        self.emit_qa_telemetry(
            Some(thread_id),
            TelemetryOutcome::Progress,
            "QA pending questions cleared",
        );
        Ok(())
    }

    pub fn clear_unanswered_questions(&self, thread_id: &str) -> Result<()> {
        let conn = self.get_connection()?;
        conn.execute(
            "DELETE FROM qa_pending_questions WHERE thread_id = ?1 AND status = 'unanswered'",
            params![thread_id],
        )?;
        self.emit_thread_updated(thread_id);
        self.emit_history_updated();
        self.emit_qa_telemetry(
            Some(thread_id),
            TelemetryOutcome::Progress,
            "QA unanswered questions cleared",
        );
        Ok(())
    }

    fn next_pending_order_index(&self, thread_id: &str) -> Result<i64> {
        let conn = self.get_connection()?;
        let max_index: i64 = conn.query_row(
            "SELECT COALESCE(MAX(order_index), -1) FROM qa_pending_questions WHERE thread_id = ?1",
            params![thread_id],
            |row| row.get(0),
        )?;
        Ok(max_index + 1)
    }

    pub fn insert_pending_questions(
        &self,
        thread_id: &str,
        questions: &[LlmQuestionItem],
    ) -> Result<Vec<QaPendingQuestion>> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        let mut inserted = Vec::new();
        let start_index = self.next_pending_order_index(thread_id)?;

        for (index, question) in questions.iter().enumerate() {
            conn.execute(
                "INSERT INTO qa_pending_questions (thread_id, field, question, status, order_index, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    thread_id,
                    question.field.trim(),
                    question.question.trim(),
                    QaPendingQuestionStatus::Unanswered.as_str(),
                    start_index + index as i64,
                    now
                ],
            )?;

            let id = conn.last_insert_rowid();
            inserted.push(QaPendingQuestion {
                id,
                thread_id: thread_id.to_string(),
                field: question.field.trim().to_string(),
                question: question.question.trim().to_string(),
                status: QaPendingQuestionStatus::Unanswered,
                order_index: index as i64,
                created_at: Self::timestamp_to_string(now),
                answered_at: None,
            });
        }

        self.emit_thread_updated(thread_id);
        self.emit_history_updated();
        self.emit_qa_telemetry(
            Some(thread_id),
            TelemetryOutcome::Progress,
            "QA pending questions inserted",
        );

        Ok(inserted)
    }

    pub fn mark_pending_question_answered(&self, thread_id: &str, question_id: i64) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        conn.execute(
            "UPDATE qa_pending_questions
             SET status = ?1, answered_at = ?2
             WHERE id = ?3 AND thread_id = ?4",
            params![
                QaPendingQuestionStatus::Answered.as_str(),
                now,
                question_id,
                thread_id
            ],
        )?;
        self.emit_thread_updated(thread_id);
        self.emit_history_updated();
        self.emit_qa_telemetry(
            Some(thread_id),
            TelemetryOutcome::Progress,
            "QA pending question answered",
        );
        Ok(())
    }

    pub fn get_thread_record(&self, thread_id: &str) -> Result<Option<QaThreadRecord>> {
        let conn = self.get_connection()?;
        conn.query_row(
            "SELECT id, transcript_id, status, step_index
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
        pending_question_id: Option<i64>,
        question: &str,
        answer: &str,
    ) -> Result<bool> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();
        let result = conn.execute(
            "INSERT INTO qa_entries (thread_id, step_index, pending_question_id, question, answer, created_at, cleaned_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                thread_id,
                step_index,
                pending_question_id,
                question,
                answer,
                now,
                Option::<i64>::None
            ],
        );

        match result {
            Ok(_) => {
                self.emit_thread_updated(thread_id);
                self.emit_history_updated();
                self.emit_qa_telemetry(
                    Some(thread_id),
                    TelemetryOutcome::Progress,
                    "QA entry inserted",
                );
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
        self.emit_qa_telemetry(
            Some(thread_id),
            TelemetryOutcome::Success,
            "QA draft narrative updated",
        );

        Ok(())
    }
}
