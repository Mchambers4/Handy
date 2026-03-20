use crate::managers::history::{ArchivedListQuery, HistoryEntry, HistoryManager, PassOnEntry};
use crate::tray::set_idle_like_tray_icon;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::Arc;
use tauri::{AppHandle, State};

fn build_archive_mutation_result(id: i64, state: &str, changed: bool) -> ArchiveMutationResult {
    ArchiveMutationResult {
        id,
        state: state.to_string(),
        changed,
    }
}

fn validate_archived_list_query(query: &ArchivedListQuery) -> Result<(usize, usize, bool), String> {
    if let (Some(date_from), Some(date_to)) = (query.date_from, query.date_to) {
        if date_from > date_to {
            return Err("Invalid date range: date_from must be <= date_to".to_string());
        }
    }

    let limit = query.limit.unwrap_or(50).clamp(1, 50);
    let offset = query.offset;
    let has_previous = offset > 0;

    Ok((limit, offset, has_previous))
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct ArchiveMutationResult {
    pub id: i64,
    pub state: String,
    pub changed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct ArchivedHistoryEntriesResponse {
    pub items: Vec<HistoryEntry>,
    pub offset: usize,
    pub limit: usize,
    pub has_previous: bool,
    pub has_next: bool,
    pub total: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct PassOnHistoryEntriesResponse {
    pub items: Vec<PassOnEntry>,
    pub offset: usize,
    pub limit: usize,
    pub has_previous: bool,
    pub has_next: bool,
    pub total: Option<usize>,
}

#[tauri::command]
#[specta::specta]
pub async fn get_history_entries(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
) -> Result<Vec<HistoryEntry>, String> {
    history_manager
        .get_history_entries()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn list_archived_history_entries(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    query: ArchivedListQuery,
) -> Result<ArchivedHistoryEntriesResponse, String> {
    let (limit, offset, has_previous) = validate_archived_list_query(&query)?;

    let (items, has_next) = history_manager
        .list_archived_entries(query)
        .await
        .map_err(|e| e.to_string())?;

    Ok(ArchivedHistoryEntriesResponse {
        items,
        offset,
        limit,
        has_previous,
        has_next,
        total: None,
    })
}

#[tauri::command]
#[specta::specta]
pub async fn list_pass_on_history_entries(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    query: ArchivedListQuery,
) -> Result<PassOnHistoryEntriesResponse, String> {
    let (limit, offset, has_previous) = validate_archived_list_query(&query)?;

    let (items, has_next) = history_manager
        .list_pass_on_entries(query)
        .await
        .map_err(|e| e.to_string())?;

    Ok(PassOnHistoryEntriesResponse {
        items,
        offset,
        limit,
        has_previous,
        has_next,
        total: None,
    })
}

#[tauri::command]
#[specta::specta]
pub async fn toggle_history_entry_saved(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    id: i64,
) -> Result<(), String> {
    history_manager
        .toggle_saved_status(id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_audio_file_path(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    file_name: String,
) -> Result<String, String> {
    let path = history_manager.get_audio_file_path(&file_name);
    path.to_str()
        .ok_or_else(|| "Invalid file path".to_string())
        .map(|s| s.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_audio_file_bytes(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    key_service: State<'_, Arc<crate::managers::key_service::KeyService>>,
    entry_id: String,
) -> Result<Vec<u8>, String> {
    history_manager
        .get_audio_file_bytes(&entry_id, &key_service)
        .await
        .map_err(|e| e.to_string())
}













#[tauri::command]
#[specta::specta]
pub async fn archive_history_entry(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    id: i64,
) -> Result<ArchiveMutationResult, String> {
    let changed = history_manager
        .archive_entry(id)
        .await
        .map_err(|e| e.to_string())?;

    set_idle_like_tray_icon(&app);
    Ok(build_archive_mutation_result(id, "archived", changed))
}






#[tauri::command]
#[specta::specta]
pub async fn unarchive_history_entry(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    id: i64,
) -> Result<ArchiveMutationResult, String> {
    let changed = history_manager
        .unarchive_entry(id)
        .await
        .map_err(|e| e.to_string())?;

    set_idle_like_tray_icon(&app);
    Ok(build_archive_mutation_result(id, "active", changed))
}

#[tauri::command]
#[specta::specta]
pub async fn retract_pass_on_history_entry(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    id: i64,
) -> Result<ArchiveMutationResult, String> {
    let changed = history_manager
        .retract_pass_on_entry(id)
        .await
        .map_err(|e| e.to_string())?;

    set_idle_like_tray_icon(&app);
    Ok(build_archive_mutation_result(id, "active", changed))
}

#[tauri::command]
#[specta::specta]
pub async fn update_history_limit(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    limit: usize,
) -> Result<(), String> {
    let mut settings = crate::settings::get_settings(&app);
    settings.history_limit = limit;
    crate::settings::write_settings(&app, settings);

    history_manager
        .cleanup_old_entries()
        .map_err(|e| e.to_string())?;

    set_idle_like_tray_icon(&app);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn update_recording_retention_period(
    app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
    period: String,
) -> Result<(), String> {
    use crate::settings::RecordingRetentionPeriod;

    let retention_period = match period.as_str() {
        "never" => RecordingRetentionPeriod::Never,
        "preserve_limit" => RecordingRetentionPeriod::PreserveLimit,
        "days3" => RecordingRetentionPeriod::Days3,
        "weeks2" => RecordingRetentionPeriod::Weeks2,
        "months3" => RecordingRetentionPeriod::Months3,
        _ => return Err(format!("Invalid retention period: {}", period)),
    };

    let mut settings = crate::settings::get_settings(&app);
    settings.recording_retention_period = retention_period;
    crate::settings::write_settings(&app, settings);

    history_manager
        .cleanup_old_entries()
        .map_err(|e| e.to_string())?;

    set_idle_like_tray_icon(&app);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn trigger_sync_now(
    _app: AppHandle,
    history_manager: State<'_, Arc<HistoryManager>>,
) -> Result<(), String> {
    history_manager
        .trigger_sync()
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_archived_query_rejects_invalid_date_range() {
        let query = ArchivedListQuery {
            limit: Some(50),
            offset: 0,
            query: None,
            date_from: Some(20),
            date_to: Some(10),
        };

        let result = validate_archived_list_query(&query);
        assert!(result.is_err());
    }

    #[test]
    fn validate_archived_query_clamps_limit_and_flags_previous_page() {
        let query = ArchivedListQuery {
            limit: Some(99),
            offset: 50,
            query: None,
            date_from: None,
            date_to: None,
        };

        let (limit, offset, has_previous) =
            validate_archived_list_query(&query).expect("valid query");
        assert_eq!(limit, 50);
        assert_eq!(offset, 50);
        assert!(has_previous);
    }

    #[test]
    fn build_archive_mutation_result_returns_archive_payload_shape() {
        let result = build_archive_mutation_result(42, "archived", true);
        assert_eq!(result.id, 42);
        assert_eq!(result.state, "archived");
        assert!(result.changed);
    }

    #[test]
    fn build_archive_mutation_result_returns_unarchive_payload_shape() {
        let result = build_archive_mutation_result(42, "active", false);
        assert_eq!(result.id, 42);
        assert_eq!(result.state, "active");
        assert!(!result.changed);
    }
}
