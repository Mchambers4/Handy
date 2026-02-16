#[allow(dead_code)]
#[path = "../../src/managers/debug_logs.rs"]
mod debug_logs;

use std::collections::{HashMap, VecDeque};

use debug_logs::{
    DebugLogSeverity, DiagnosticEvent, TelemetryOutcome, TelemetryQuery, TelemetryStage,
};

fn make_event(ts: i64, seq: u64, session_id: Option<&str>) -> DiagnosticEvent {
    DiagnosticEvent {
        id: format!("evt-{seq}"),
        timestamp: ts,
        severity: DebugLogSeverity::Info,
        tag: "feature.capture".to_string(),
        message: format!("event-{seq}"),
        source: Some("test".to_string()),
        context: None,
        ts,
        seq,
        level: DebugLogSeverity::Info,
        event: "test.event".to_string(),
        stage: TelemetryStage::System,
        outcome: TelemetryOutcome::Progress,
        session_id: session_id.map(|value| value.to_string()),
        entity_ids: None,
        duration_ms: None,
        error: None,
        safe_context: Some(HashMap::new()),
    }
}

#[test]
fn state_round_trip_preserves_events_and_counters() {
    let mut events = VecDeque::new();
    events.push_back(make_event(100, 1, Some("s1")));
    events.push_back(make_event(200, 2, Some("s1")));

    let serialized = debug_logs::DebugLogsManager::serialize_state_for_tests(events, 3, 77, 88)
        .expect("state should serialize");

    let (events_after, dropped_count, next_id, next_seq) =
        debug_logs::DebugLogsManager::deserialize_state_for_tests(&serialized)
            .expect("state should deserialize");

    assert_eq!(events_after.len(), 2);
    assert_eq!(dropped_count, 3);
    assert_eq!(next_id, 77);
    assert_eq!(next_seq, 88);
}

#[test]
fn bounded_query_result_can_replay_restart_snapshot() {
    let events = vec![
        make_event(100, 1, Some("s1")),
        make_event(200, 2, Some("s1")),
        make_event(300, 3, Some("s2")),
    ];

    let query = TelemetryQuery {
        since_ts: Some(150),
        levels: None,
        stages: None,
        session_id: Some("s1".to_string()),
        limit: Some(10),
    };

    let filtered = debug_logs::DebugLogsManager::query_events_from_slice_for_tests(&events, &query);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].seq, 2);
}

#[test]
fn capacity_eviction_drops_oldest_first() {
    let mut events = VecDeque::new();
    events.push_back(make_event(100, 1, Some("s1")));
    events.push_back(make_event(200, 2, Some("s1")));
    events.push_back(make_event(300, 3, Some("s1")));

    let mut dropped_count = 0;
    debug_logs::DebugLogsManager::apply_capacity_for_tests(&mut events, 2, &mut dropped_count);

    assert_eq!(dropped_count, 1);
    assert_eq!(events.len(), 2);
    assert_eq!(events.front().map(|event| event.seq), Some(2));
    assert_eq!(events.back().map(|event| event.seq), Some(3));
}
