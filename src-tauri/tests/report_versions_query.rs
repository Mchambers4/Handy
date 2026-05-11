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
fn list_and_get_return_expected_order_and_statuses() {
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("history.db");

    let conn = Connection::open(&db_path).expect("open sqlite");
    setup_schema(&conn);
    conn.execute("INSERT INTO transcription_history (id) VALUES (7)", [])
        .expect("insert history");
    drop(conn);

    let manager = ReportVersionsManager::new_for_tests(db_path);

    let v1 = manager
        .create_report_version_from_manual(7, "Initial draft", None)
        .expect("create v1");
    let _v2 = manager
        .create_report_version_from_llm(
            7,
            "LLM refresh",
            report_versions::ReportVersionSourceType::Llm,
            None,
        )
        .expect("create v2");
    let v3 = manager
        .finalize_report_version(&v1)
        .expect("create final clone as v3");

    let listed = manager.list_report_versions(7).expect("list versions");
    assert_eq!(listed.len(), 3);
    assert_eq!(listed[0].version_number, 3);
    assert_eq!(listed[1].version_number, 2);
    assert_eq!(listed[2].version_number, 1);

    assert!(matches!(listed[0].status, ReportVersionStatus::Final));
    assert!(matches!(listed[1].status, ReportVersionStatus::Draft));

    let retrieved = manager
        .get_report_version(&v3)
        .expect("get final")
        .expect("final exists");
    assert!(matches!(retrieved.status, ReportVersionStatus::Final));
    assert_eq!(retrieved.version_number, 3);
}
