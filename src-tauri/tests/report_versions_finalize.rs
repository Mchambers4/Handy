#[allow(dead_code)]
#[path = "../src/managers/report_versions.rs"]
mod report_versions;

use report_versions::{ReportVersionStatus, ReportVersionsManager};
use rusqlite::Connection;
use tempfile::TempDir;

fn setup_schema(conn: &Connection) {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS transcription_history (
            id INTEGER PRIMARY KEY
        );

        CREATE TABLE IF NOT EXISTS report_versions (
            id TEXT PRIMARY KEY,
            history_entry_id INTEGER NOT NULL,
            version_number INTEGER NOT NULL,
            status TEXT NOT NULL,
            source_type TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            content TEXT NOT NULL,
            manual_modified INTEGER NOT NULL DEFAULT 0,
            metadata_json TEXT NULL,
            FOREIGN KEY(history_entry_id) REFERENCES transcription_history(id)
        );

        CREATE UNIQUE INDEX IF NOT EXISTS idx_report_versions_history_entry_version
        ON report_versions(history_entry_id, version_number);
        ",
    )
    .expect("schema setup should succeed");
}

#[test]
fn finalize_creates_new_final_version_and_keeps_source_draft() {
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("history.db");

    let conn = Connection::open(&db_path).expect("open sqlite");
    setup_schema(&conn);
    conn.execute("INSERT INTO transcription_history (id) VALUES (42)", [])
        .expect("insert history");
    drop(conn);

    let manager = ReportVersionsManager::new_for_tests(db_path);

    let draft_id = manager
        .create_report_version_from_manual(42, "Officer-authored narrative", None)
        .expect("create draft");

    let final_id = manager
        .finalize_report_version(&draft_id)
        .expect("finalize should create new final");

    assert_ne!(draft_id, final_id);

    let draft = manager
        .get_report_version(&draft_id)
        .expect("get draft")
        .expect("draft exists");
    let final_version = manager
        .get_report_version(&final_id)
        .expect("get final")
        .expect("final exists");

    assert!(matches!(draft.status, ReportVersionStatus::Draft));
    assert!(matches!(final_version.status, ReportVersionStatus::Final));
    assert_eq!(draft.content, final_version.content);
    assert_eq!(draft.version_number + 1, final_version.version_number);
}
