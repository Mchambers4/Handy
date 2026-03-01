#[allow(dead_code)]
#[path = "../src/managers/report_versions.rs"]
mod report_versions;

use report_versions::ReportVersionsManager;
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

        CREATE INDEX IF NOT EXISTS idx_report_versions_history_entry_id
        ON report_versions(history_entry_id);

        CREATE UNIQUE INDEX IF NOT EXISTS idx_report_versions_history_entry_version
        ON report_versions(history_entry_id, version_number);
        ",
    )
    .expect("schema setup should succeed");
}

#[test]
fn version_number_increments_per_history_entry() {
    let temp = TempDir::new().expect("temp dir");
    let db_path = temp.path().join("history.db");

    let conn = Connection::open(&db_path).expect("open sqlite");
    setup_schema(&conn);
    conn.execute("INSERT INTO transcription_history (id) VALUES (1)", [])
        .expect("insert history 1");
    conn.execute("INSERT INTO transcription_history (id) VALUES (2)", [])
        .expect("insert history 2");
    drop(conn);

    let manager = ReportVersionsManager::new_for_tests(db_path);

    manager
        .create_report_version_from_manual(1, "Draft A", None)
        .expect("create version 1/1");
    manager
        .create_report_version_from_manual(1, "Draft B", None)
        .expect("create version 1/2");
    manager
        .create_report_version_from_manual(2, "Draft C", None)
        .expect("create version 2/1");

    let history_one = manager.list_report_versions(1).expect("list history 1");
    assert_eq!(history_one.len(), 2);
    assert_eq!(history_one[0].version_number, 2);
    assert_eq!(history_one[1].version_number, 1);

    let history_two = manager.list_report_versions(2).expect("list history 2");
    assert_eq!(history_two.len(), 1);
    assert_eq!(history_two[0].version_number, 1);
}
