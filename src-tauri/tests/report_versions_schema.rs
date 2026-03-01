#[test]
fn history_migrations_include_report_versions_table_and_indexes() {
    let source = std::fs::read_to_string("src/managers/history.rs")
        .expect("history manager source should be readable");

    assert!(
        source.contains("CREATE TABLE IF NOT EXISTS report_versions"),
        "report_versions table migration missing"
    );
    assert!(
        source.contains("idx_report_versions_history_entry_id"),
        "report_versions history_entry index missing"
    );
    assert!(
        source.contains("history_entry_id, version_number"),
        "report_versions unique version index migration missing"
    );
}
