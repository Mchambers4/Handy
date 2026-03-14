#[allow(dead_code)]
#[path = "../src/managers/report_versions.rs"]
mod report_versions;

use report_versions::{PassOnStatus, PassOnStatusUpdatedPayload, ReportVersionsManager};
use tempfile::TempDir;

#[test]
fn submit_pass_on_returns_queued_status() {
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("history.db");

    let manager = ReportVersionsManager::new_for_tests(db_path);

    let status = manager
        .submit_pass_on(42, "final-version-123")
        .expect("submit pass-on should return status");

    assert!(matches!(status, PassOnStatus::Queued));
}

#[test]
fn pass_on_status_payload_contains_expected_fields() {
    let payload = PassOnStatusUpdatedPayload {
        history_entry_id: 42,
        status: PassOnStatus::Queued,
        final_version_id: Some("final-version-123".to_string()),
    };

    assert_eq!(payload.history_entry_id, 42);
    assert!(matches!(payload.status, PassOnStatus::Queued));
    assert_eq!(
        payload.final_version_id.as_deref(),
        Some("final-version-123")
    );
}
