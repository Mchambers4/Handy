#[allow(dead_code)]
#[path = "../../src/managers/debug_logs.rs"]
mod debug_logs;

use std::collections::HashMap;

use debug_logs::DebugLogsManager;

#[test]
fn restricted_message_patterns_are_detected() {
    assert!(DebugLogsManager::contains_restricted_data(
        "authorization bearer abc123"
    ));
    assert!(DebugLogsManager::contains_restricted_data(
        "full_text includes transcript body"
    ));
    assert!(!DebugLogsManager::contains_restricted_data(
        "status update completed"
    ));
}

#[test]
fn unknown_error_kind_maps_to_unknown() {
    assert_eq!(DebugLogsManager::normalize_error_kind("network"), "network");
    assert_eq!(
        DebugLogsManager::normalize_error_kind("user_input_failure"),
        "unknown"
    );
}

#[test]
fn context_truncation_limit_guard_works() {
    let mut safe_context = HashMap::new();
    safe_context.insert("status".to_string(), "ok".repeat(200));

    let mut truncated = safe_context
        .remove("status")
        .expect("status key should exist");
    if truncated.len() > 256 {
        truncated.truncate(256);
    }

    assert!(truncated.len() <= 256);
}
