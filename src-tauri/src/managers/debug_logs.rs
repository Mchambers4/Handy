use log::error;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

pub const DEBUG_LOGS_EVENT_NAME: &str = "debug-logs-updated";
pub const FALLBACK_TAG: &str = "uncategorized";
pub const DEFAULT_BUFFER_CAPACITY: usize = 2000;
const TELEMETRY_STORE_FILE: &str = "telemetry-v1.json";
const CONTEXT_VALUE_MAX_LEN: usize = 256;
const REDACTED_VALUE: &str = "[redacted]";

const RESTRICTED_DATA_PATTERNS: &[&str] = &[
    "transcription_text",
    "transcript",
    "full_text",
    "context_text",
    "authorization",
    "bearer ",
    "api_key",
    "token",
    "password",
    "secret",
    "prompt",
];

const ALLOWED_ERROR_KINDS: &[&str] = &[
    "validation",
    "network",
    "io",
    "timeout",
    "upstream",
    "system",
    "unknown",
];

const SAFE_CONTEXT_KEYS: &[&str] = &[
    "trigger",
    "component",
    "action",
    "status",
    "provider",
    "model",
    "operation",
    "attempt",
    "retry",
    "reason",
    "request_id",
    "queue_wait_ms",
    "in_flight_count",
];

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DebugLogSeverity {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TelemetryStage {
    Ui,
    Audio,
    Asr,
    PostProcess,
    Persistence,
    Llm,
    Tts,
    Sync,
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TelemetryOutcome {
    Started,
    Progress,
    Success,
    Error,
    Cancelled,
    Timeout,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, Default)]
pub struct TelemetryEntityIds {
    pub history_entry_id: Option<String>,
    pub qa_thread_id: Option<String>,
    pub note_id: Option<String>,
    pub download_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct TelemetryError {
    pub kind: String,
    pub message_sanitized: Option<String>,
    pub code: Option<String>,
    pub retryable: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct TelemetryQuery {
    pub since_ts: Option<i64>,
    pub levels: Option<Vec<DebugLogSeverity>>,
    pub stages: Option<Vec<TelemetryStage>>,
    pub session_id: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct TelemetryQueryResult {
    pub events: Vec<DiagnosticEvent>,
    pub total: usize,
    pub dropped_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct TelemetryExportResult {
    pub session_id: String,
    pub events: Vec<DiagnosticEvent>,
    pub pretty_json: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct DiagnosticEvent {
    pub id: String,
    pub timestamp: i64,
    pub severity: DebugLogSeverity,
    pub tag: String,
    pub message: String,
    pub source: Option<String>,
    pub context: Option<String>,
    pub ts: i64,
    pub seq: u64,
    pub level: DebugLogSeverity,
    pub event: String,
    pub stage: TelemetryStage,
    pub outcome: TelemetryOutcome,
    pub session_id: Option<String>,
    pub entity_ids: Option<TelemetryEntityIds>,
    pub duration_ms: Option<u64>,
    pub error: Option<TelemetryError>,
    pub safe_context: Option<HashMap<String, String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct DebugLogsSnapshot {
    pub events: Vec<DiagnosticEvent>,
    pub available_severities: Vec<DebugLogSeverity>,
    pub available_stages: Vec<TelemetryStage>,
    pub available_outcomes: Vec<TelemetryOutcome>,
    pub available_tags: Vec<String>,
    pub buffer_capacity: usize,
    pub dropped_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct DebugLogTaxonomy {
    pub tags: Vec<String>,
    pub version: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct DebugLogSubscription {
    pub event_name: String,
}

#[derive(Default)]
struct DebugLogsState {
    events: VecDeque<DiagnosticEvent>,
    dropped_count: usize,
    next_id: u64,
    next_seq: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PersistedDebugLogsState {
    events: VecDeque<DiagnosticEvent>,
    dropped_count: usize,
    next_id: u64,
    next_seq: u64,
}

#[derive(Clone, Debug)]
pub struct TelemetryEventInput {
    pub level: DebugLogSeverity,
    pub event: String,
    pub stage: TelemetryStage,
    pub outcome: TelemetryOutcome,
    pub tag: String,
    pub message: String,
    pub source: Option<String>,
    pub context: Option<String>,
    pub session_id: Option<String>,
    pub entity_ids: Option<TelemetryEntityIds>,
    pub duration_ms: Option<u64>,
    pub error: Option<TelemetryError>,
    pub safe_context: Option<HashMap<String, String>>,
}

pub struct DebugLogsManager {
    app_handle: AppHandle,
    state: Mutex<DebugLogsState>,
    capacity: usize,
    taxonomy: Vec<String>,
    store_file_path: PathBuf,
}

impl DebugLogsManager {
    pub fn new(app_handle: &AppHandle) -> Self {
        let store_file_path = app_handle
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(TELEMETRY_STORE_FILE);

        let loaded_state = Self::load_state_from_disk(&store_file_path).unwrap_or_default();

        Self {
            app_handle: app_handle.clone(),
            state: Mutex::new(loaded_state),
            capacity: DEFAULT_BUFFER_CAPACITY,
            taxonomy: Self::default_taxonomy(),
            store_file_path,
        }
    }

    pub fn get_snapshot(
        &self,
        severities: Option<Vec<DebugLogSeverity>>,
        tags: Option<Vec<String>>,
    ) -> DebugLogsSnapshot {
        let state = self.state.lock().expect("debug logs state lock poisoned");

        let filtered_events = state
            .events
            .iter()
            .filter(|event| Self::event_matches(event, severities.as_ref(), tags.as_ref()))
            .cloned()
            .collect::<Vec<_>>();

        DebugLogsSnapshot {
            events: filtered_events,
            available_severities: vec![
                DebugLogSeverity::Debug,
                DebugLogSeverity::Info,
                DebugLogSeverity::Warn,
                DebugLogSeverity::Error,
            ],
            available_stages: vec![
                TelemetryStage::Ui,
                TelemetryStage::Audio,
                TelemetryStage::Asr,
                TelemetryStage::PostProcess,
                TelemetryStage::Persistence,
                TelemetryStage::Llm,
                TelemetryStage::Tts,
                TelemetryStage::Sync,
                TelemetryStage::System,
            ],
            available_outcomes: vec![
                TelemetryOutcome::Started,
                TelemetryOutcome::Progress,
                TelemetryOutcome::Success,
                TelemetryOutcome::Error,
                TelemetryOutcome::Cancelled,
                TelemetryOutcome::Timeout,
            ],
            available_tags: self.taxonomy.clone(),
            buffer_capacity: self.capacity,
            dropped_count: state.dropped_count,
        }
    }

    pub fn get_taxonomy(&self) -> DebugLogTaxonomy {
        DebugLogTaxonomy {
            tags: self.taxonomy.clone(),
            version: Some("v1".to_string()),
        }
    }

    pub fn subscribe(&self) -> DebugLogSubscription {
        DebugLogSubscription {
            event_name: DEBUG_LOGS_EVENT_NAME.to_string(),
        }
    }

    pub fn push_event(
        &self,
        message: String,
        severity: DebugLogSeverity,
        tag: String,
        source: Option<String>,
        context: Option<String>,
    ) -> DiagnosticEvent {
        self.push_telemetry_event(TelemetryEventInput {
            level: severity,
            event: "legacy_log".to_string(),
            stage: Self::stage_from_tag(&tag),
            outcome: TelemetryOutcome::Progress,
            tag,
            message,
            source,
            context,
            session_id: None,
            entity_ids: None,
            duration_ms: None,
            error: None,
            safe_context: None,
        })
    }

    pub fn push_telemetry_event(&self, input: TelemetryEventInput) -> DiagnosticEvent {
        let normalized_tag = self.normalize_tag(&input.tag);
        let sanitized_error = input.error.map(Self::sanitize_error);
        let sanitized_message = Self::sanitize_message(input.message);
        let message = if Self::contains_restricted_data(&sanitized_message) {
            REDACTED_VALUE.to_string()
        } else {
            sanitized_message
        };
        let context = input
            .context
            .map(Self::sanitize_message)
            .filter(|ctx| !Self::contains_restricted_data(ctx));
        let safe_context = input
            .safe_context
            .map(Self::sanitize_context)
            .filter(|ctx| !ctx.is_empty());

        let event = {
            let mut state = self.state.lock().expect("debug logs state lock poisoned");

            state.next_id += 1;
            state.next_seq += 1;
            let timestamp = current_unix_millis();

            let event = DiagnosticEvent {
                id: format!("evt-{}", state.next_id),
                timestamp,
                severity: input.level.clone(),
                tag: normalized_tag,
                message,
                source: input.source,
                context,
                ts: timestamp,
                seq: state.next_seq,
                level: input.level,
                event: input.event,
                stage: input.stage,
                outcome: input.outcome,
                session_id: input.session_id,
                entity_ids: input.entity_ids,
                duration_ms: input.duration_ms,
                error: sanitized_error,
                safe_context,
            };

            state.events.push_back(event.clone());
            let mut dropped_count = state.dropped_count;
            Self::apply_capacity_for_tests(&mut state.events, self.capacity, &mut dropped_count);
            state.dropped_count = dropped_count;
            let _ = self.persist_state(&state);
            event
        };

        if let Err(err) = self.app_handle.emit(DEBUG_LOGS_EVENT_NAME, &event) {
            error!("Failed to emit debug logs event: {}", err);
        }

        event
    }

    pub fn apply_capacity_for_tests(
        events: &mut VecDeque<DiagnosticEvent>,
        capacity: usize,
        dropped_count: &mut usize,
    ) {
        while events.len() > capacity {
            events.pop_front();
            *dropped_count += 1;
        }
    }

    pub fn query_events(&self, query: TelemetryQuery) -> TelemetryQueryResult {
        let state = self.state.lock().expect("debug logs state lock poisoned");

        let events = Self::query_events_from_slice_for_tests(
            &state.events.iter().cloned().collect::<Vec<_>>(),
            &query,
        );

        let total = events.len();
        let limited_events = if let Some(limit) = query.limit {
            events.into_iter().take(limit).collect::<Vec<_>>()
        } else {
            events
        };

        TelemetryQueryResult {
            events: limited_events,
            total,
            dropped_count: state.dropped_count,
        }
    }

    pub fn clear_events(&self) {
        let mut state = self.state.lock().expect("debug logs state lock poisoned");
        state.events.clear();
        state.dropped_count = 0;
        let _ = self.persist_state(&state);
    }

    pub fn export_session(&self, session_id: &str) -> Result<TelemetryExportResult, String> {
        let state = self.state.lock().expect("debug logs state lock poisoned");

        let mut events = state
            .events
            .iter()
            .filter(|event| event.session_id.as_deref() == Some(session_id))
            .cloned()
            .collect::<Vec<_>>();

        Self::sort_events_deterministic(&mut events);

        if events.is_empty() {
            return Err(format!(
                "No telemetry events found for session_id: {}",
                session_id
            ));
        }

        let pretty_json = serde_json::to_string_pretty(&events)
            .map_err(|error| format!("Failed to serialize session export: {}", error))?;

        Ok(TelemetryExportResult {
            session_id: session_id.to_string(),
            events,
            pretty_json,
        })
    }

    fn normalize_tag(&self, tag: &str) -> String {
        if self.taxonomy.iter().any(|value| value == tag) {
            return tag.to_string();
        }
        FALLBACK_TAG.to_string()
    }

    fn stage_from_tag(tag: &str) -> TelemetryStage {
        if tag.contains("audio") {
            return TelemetryStage::Audio;
        }
        if tag.contains("sync") {
            return TelemetryStage::Sync;
        }
        if tag.contains("capture") {
            return TelemetryStage::Asr;
        }
        if tag.contains("history") || tag.contains("notes") {
            return TelemetryStage::Persistence;
        }
        TelemetryStage::System
    }

    fn sanitize_error(error: TelemetryError) -> TelemetryError {
        TelemetryError {
            kind: Self::normalize_error_kind(&error.kind),
            message_sanitized: error.message_sanitized.map(Self::sanitize_message),
            code: error.code.map(Self::sanitize_message),
            retryable: error.retryable,
        }
    }

    pub fn normalize_error_kind(kind: &str) -> String {
        let normalized = kind.trim().to_ascii_lowercase();
        if ALLOWED_ERROR_KINDS.contains(&normalized.as_str()) {
            normalized
        } else {
            "unknown".to_string()
        }
    }

    pub fn contains_restricted_data(value: &str) -> bool {
        let normalized = value.to_ascii_lowercase();
        RESTRICTED_DATA_PATTERNS
            .iter()
            .any(|pattern| normalized.contains(pattern))
    }

    fn sanitize_message(mut input: String) -> String {
        input = input.replace('\\', "/");

        if input.contains(":/") {
            input = input
                .split_whitespace()
                .map(|segment| {
                    if segment.contains(":/") || segment.starts_with('/') {
                        "[redacted-path]".to_string()
                    } else {
                        segment.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
        }

        if input.len() > CONTEXT_VALUE_MAX_LEN {
            input.truncate(CONTEXT_VALUE_MAX_LEN);
        }

        input
    }

    fn sanitize_context(input: HashMap<String, String>) -> HashMap<String, String> {
        input
            .into_iter()
            .filter(|(key, _)| SAFE_CONTEXT_KEYS.contains(&key.as_str()))
            .map(|(key, mut value)| {
                if value.len() > CONTEXT_VALUE_MAX_LEN {
                    value.truncate(CONTEXT_VALUE_MAX_LEN);
                }
                if Self::contains_restricted_data(&value) {
                    (key, REDACTED_VALUE.to_string())
                } else {
                    (key, value)
                }
            })
            .collect()
    }

    fn event_matches_query(event: &DiagnosticEvent, query: &TelemetryQuery) -> bool {
        let since_match = query.since_ts.map(|ts| event.ts >= ts).unwrap_or(true);
        let level_match = query
            .levels
            .as_ref()
            .filter(|levels| !levels.is_empty())
            .map(|levels| levels.iter().any(|level| level == &event.level))
            .unwrap_or(true);
        let stage_match = query
            .stages
            .as_ref()
            .filter(|stages| !stages.is_empty())
            .map(|stages| stages.iter().any(|stage| stage == &event.stage))
            .unwrap_or(true);
        let session_match = query
            .session_id
            .as_ref()
            .map(|session_id| event.session_id.as_ref() == Some(session_id))
            .unwrap_or(true);

        since_match && level_match && stage_match && session_match
    }

    fn sort_events_deterministic(events: &mut Vec<DiagnosticEvent>) {
        events.sort_by_key(|event| (event.ts, event.seq));
    }

    pub fn query_events_from_slice_for_tests(
        events: &[DiagnosticEvent],
        query: &TelemetryQuery,
    ) -> Vec<DiagnosticEvent> {
        let mut filtered = events
            .iter()
            .filter(|event| Self::event_matches_query(event, query))
            .cloned()
            .collect::<Vec<_>>();

        Self::sort_events_deterministic(&mut filtered);
        filtered
    }

    #[cfg(test)]
    pub fn serialize_state_for_tests(
        events: VecDeque<DiagnosticEvent>,
        dropped_count: usize,
        next_id: u64,
        next_seq: u64,
    ) -> Result<String, String> {
        let persisted = PersistedDebugLogsState {
            events,
            dropped_count,
            next_id,
            next_seq,
        };

        serde_json::to_string(&persisted)
            .map_err(|error| format!("Failed to serialize telemetry state: {}", error))
    }

    #[cfg(test)]
    pub fn deserialize_state_for_tests(
        payload: &str,
    ) -> Option<(VecDeque<DiagnosticEvent>, usize, u64, u64)> {
        let parsed = serde_json::from_str::<PersistedDebugLogsState>(payload).ok()?;
        Some((
            parsed.events,
            parsed.dropped_count,
            parsed.next_id,
            parsed.next_seq,
        ))
    }

    fn persist_state(&self, state: &DebugLogsState) -> Result<(), String> {
        if let Some(parent_dir) = self.store_file_path.parent() {
            fs::create_dir_all(parent_dir)
                .map_err(|error| format!("Failed to create telemetry dir: {}", error))?;
        }

        let persisted = PersistedDebugLogsState {
            events: state.events.clone(),
            dropped_count: state.dropped_count,
            next_id: state.next_id,
            next_seq: state.next_seq,
        };

        let serialized = serde_json::to_string(&persisted)
            .map_err(|error| format!("Failed to serialize telemetry state: {}", error))?;

        fs::write(&self.store_file_path, serialized)
            .map_err(|error| format!("Failed to persist telemetry state: {}", error))
    }

    fn load_state_from_disk(store_file_path: &PathBuf) -> Option<DebugLogsState> {
        let payload = fs::read_to_string(store_file_path).ok()?;
        let parsed = serde_json::from_str::<PersistedDebugLogsState>(&payload).ok()?;

        Some(DebugLogsState {
            events: parsed.events,
            dropped_count: parsed.dropped_count,
            next_id: parsed.next_id,
            next_seq: parsed.next_seq,
        })
    }

    fn event_matches(
        event: &DiagnosticEvent,
        severities: Option<&Vec<DebugLogSeverity>>,
        tags: Option<&Vec<String>>,
    ) -> bool {
        let severity_match = severities
            .filter(|list| !list.is_empty())
            .map(|list| list.iter().any(|value| value == &event.severity))
            .unwrap_or(true);

        let tag_match = tags
            .filter(|list| !list.is_empty())
            .map(|list| list.iter().any(|value| value == &event.tag))
            .unwrap_or(true);

        severity_match && tag_match
    }

    fn default_taxonomy() -> Vec<String> {
        vec![
            "feature.capture".to_string(),
            "feature.history".to_string(),
            "feature.llm".to_string(),
            "feature.notes".to_string(),
            "operational.sync".to_string(),
            "operational.audio".to_string(),
            "operational.shortcut".to_string(),
            "architectural.command".to_string(),
            "architectural.manager".to_string(),
            FALLBACK_TAG.to_string(),
        ]
    }
}

fn current_unix_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}
