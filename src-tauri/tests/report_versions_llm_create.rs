#[allow(dead_code)]
#[path = "../src/managers/report_versions.rs"]
mod report_versions;

use report_versions::{ReportVersionSourceType, ReportVersionStatus, ReportVersionsManager};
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
fn llm_create_increments_version_and_preserves_prior_content() {
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("history.db");

    let conn = Connection::open(&db_path).expect("open sqlite");
    setup_schema(&conn);
    conn.execute("INSERT INTO transcription_history (id) VALUES (9)", [])
        .expect("insert history");
    drop(conn);

    let manager = ReportVersionsManager::new_for_tests(db_path);

    let manual_id = manager
        .create_report_version_from_manual(9, "Officer manual baseline", None)
        .expect("create manual draft");

    let llm_id = manager
        .create_report_version_from_llm(
            9,
            "Refreshed LLM draft",
            ReportVersionSourceType::Llm,
            None,
        )
        .expect("create llm draft");

    let manual = manager
        .get_report_version(&manual_id)
        .expect("get manual")
        .expect("manual exists");
    let llm = manager
        .get_report_version(&llm_id)
        .expect("get llm")
        .expect("llm exists");

    assert_eq!(manual.version_number, 1);
    assert!(matches!(manual.status, ReportVersionStatus::Draft));
    assert_eq!(manual.content, "Officer manual baseline");

    assert_eq!(llm.version_number, 2);
    assert!(matches!(llm.status, ReportVersionStatus::Draft));
    assert!(matches!(llm.source_type, ReportVersionSourceType::Llm));
    assert_eq!(llm.content, "Refreshed LLM draft");

    let listed = manager.list_report_versions(9).expect("list versions");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].version_number, 2);
    assert_eq!(listed[1].version_number, 1);
}
