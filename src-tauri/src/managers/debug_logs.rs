use log::error;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

pub const DEBUG_LOGS_EVENT_NAME: &str = "debug-logs-updated";
pub const FALLBACK_TAG: &str = "uncategorized";
pub const DEFAULT_BUFFER_CAPACITY: usize = 5000;

#[derive(Clone, Debug, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DebugLogSeverity {
    Debug,
    Info,
    Warn,
    Error,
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
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct DebugLogsSnapshot {
    pub events: Vec<DiagnosticEvent>,
    pub available_severities: Vec<DebugLogSeverity>,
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
}

pub struct DebugLogsManager {
    app_handle: AppHandle,
    state: Mutex<DebugLogsState>,
    capacity: usize,
    taxonomy: Vec<String>,
}

impl DebugLogsManager {
    pub fn new(app_handle: &AppHandle) -> Self {
        Self {
            app_handle: app_handle.clone(),
            state: Mutex::new(DebugLogsState::default()),
            capacity: DEFAULT_BUFFER_CAPACITY,
            taxonomy: Self::default_taxonomy(),
        }
    }

    pub fn get_snapshot(
        &self,
        severities: Option<Vec<DebugLogSeverity>>,
        tags: Option<Vec<String>>,
    ) -> DebugLogsSnapshot {
        let state = self
            .state
            .lock()
            .expect("debug logs state lock poisoned");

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
        let normalized_tag = self.normalize_tag(&tag);
        let event = {
            let mut state = self
                .state
                .lock()
                .expect("debug logs state lock poisoned");

            while state.events.len() >= self.capacity {
                state.events.pop_front();
                state.dropped_count += 1;
            }

            state.next_id += 1;
            let event = DiagnosticEvent {
                id: format!("evt-{}", state.next_id),
                timestamp: current_unix_millis(),
                severity,
                tag: normalized_tag,
                message,
                source,
                context,
            };

            state.events.push_back(event.clone());
            event
        };

        if let Err(err) = self.app_handle.emit(DEBUG_LOGS_EVENT_NAME, &event) {
            error!("Failed to emit debug logs event: {}", err);
        }

        event
    }

    fn normalize_tag(&self, tag: &str) -> String {
        if self.taxonomy.iter().any(|value| value == tag) {
            return tag.to_string();
        }
        FALLBACK_TAG.to_string()
    }

    fn event_matches(
        event: &DiagnosticEvent,
        severities: Option<&Vec<DebugLogSeverity>>,
        tags: Option<&Vec<String>>,
    ) -> bool {
        let severity_match = severities
            .filter(|list| !list.is_empty())
            .is_none_or(|list| list.iter().any(|value| value == &event.severity));

        let tag_match = tags
            .filter(|list| !list.is_empty())
            .is_none_or(|list| list.iter().any(|value| value == &event.tag));

        severity_match && tag_match
    }

    fn default_taxonomy() -> Vec<String> {
        vec![
            "feature.capture".to_string(),
            "feature.history".to_string(),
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
