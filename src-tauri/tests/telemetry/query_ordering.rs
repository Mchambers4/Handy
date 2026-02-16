#[allow(dead_code)]
#[path = "../../src/managers/debug_logs.rs"]
mod debug_logs;

use std::collections::HashMap;

use debug_logs::{
    DebugLogSeverity, DiagnosticEvent, TelemetryOutcome, TelemetryQuery, TelemetryStage,
};

fn make_event(
    ts: i64,
    seq: u64,
    level: DebugLogSeverity,
    stage: TelemetryStage,
    session_id: Option<&str>,
) -> DiagnosticEvent {
    DiagnosticEvent {
        id: format!("evt-{seq}"),
        timestamp: ts,
        severity: level.clone(),
        tag: "feature.capture".to_string(),
        message: format!("event-{seq}"),
        source: Some("test".to_string()),
        context: None,
        ts,
        seq,
        level,
        event: "test.event".to_string(),
        stage,
        outcome: TelemetryOutcome::Progress,
        session_id: session_id.map(|value| value.to_string()),
        entity_ids: None,
        duration_ms: None,
        error: None,
        safe_context: Some(HashMap::new()),
    }
}

#[test]
fn deterministic_order_uses_ts_then_seq() {
    let events = vec![
        make_event(
            1000,
            3,
            DebugLogSeverity::Info,
            TelemetryStage::Ui,
            Some("s1"),
        ),
        make_event(
            900,
            9,
            DebugLogSeverity::Info,
            TelemetryStage::Ui,
            Some("s1"),
        ),
        make_event(
            1000,
            1,
            DebugLogSeverity::Info,
            TelemetryStage::Ui,
            Some("s1"),
        ),
    ];

    let result = debug_logs::DebugLogsManager::query_events_from_slice_for_tests(
        &events,
        &TelemetryQuery {
            since_ts: None,
            levels: None,
            stages: None,
            session_id: None,
            limit: None,
        },
    );

    let order: Vec<(i64, u64)> = result.iter().map(|event| (event.ts, event.seq)).collect();
    assert_eq!(order, vec![(900, 9), (1000, 1), (1000, 3)]);
}

#[test]
fn query_filters_apply_with_and_across_groups() {
    let events = vec![
        make_event(
            100,
            1,
            DebugLogSeverity::Info,
            TelemetryStage::Ui,
            Some("s1"),
        ),
        make_event(
            200,
            2,
            DebugLogSeverity::Error,
            TelemetryStage::Sync,
            Some("s1"),
        ),
        make_event(
            300,
            3,
            DebugLogSeverity::Error,
            TelemetryStage::Ui,
            Some("s2"),
        ),
    ];

    let filtered = debug_logs::DebugLogsManager::query_events_from_slice_for_tests(
        &events,
        &TelemetryQuery {
            since_ts: Some(150),
            levels: Some(vec![DebugLogSeverity::Error]),
            stages: Some(vec![TelemetryStage::Sync]),
            session_id: Some("s1".to_string()),
            limit: Some(5),
        },
    );

    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].seq, 2);
}
