#[allow(dead_code)]
#[path = "../../src/managers/debug_logs.rs"]
mod debug_logs;

use debug_logs::{DebugLogSeverity, TelemetryOutcome, TelemetryStage};

#[test]
fn telemetry_stage_enum_accepts_only_closed_values() {
    let parsed: TelemetryStage = serde_json::from_str("\"ui\"").expect("valid stage");
    assert!(matches!(parsed, TelemetryStage::Ui));

    let invalid = serde_json::from_str::<TelemetryStage>("\"custom_stage\"");
    assert!(invalid.is_err());
}

#[test]
fn telemetry_outcome_enum_accepts_only_closed_values() {
    let parsed: TelemetryOutcome =
        serde_json::from_str("\"success\"").expect("valid outcome");
    assert!(matches!(parsed, TelemetryOutcome::Success));

    let invalid = serde_json::from_str::<TelemetryOutcome>("\"partial_success\"");
    assert!(invalid.is_err());
}

#[test]
fn debug_log_severity_enum_accepts_only_closed_values() {
    let parsed: DebugLogSeverity =
        serde_json::from_str("\"error\"").expect("valid severity");
    assert!(matches!(parsed, DebugLogSeverity::Error));

    let invalid = serde_json::from_str::<DebugLogSeverity>("\"fatal\"");
    assert!(invalid.is_err());
}
