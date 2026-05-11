use crate::managers::history::HistoryManager;
use crate::managers::report_versions::{
    PassOnStatus, ReportVersion, ReportVersionSourceType, ReportVersionSummary,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct CreateReportVersionResponse {
    pub version_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct SubmitPassOnResponse {
    pub status: PassOnStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct CreateReportVersionFromLlmRequest {
    pub history_entry_id: i64,
    pub content: String,
    pub source_type: Option<ReportVersionSourceType>,
    pub metadata_json: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct CreateReportVersionFromManualRequest {
    pub history_entry_id: i64,
    pub content: String,
    pub metadata_json: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type)]
pub struct SubmitPassOnRequest {
    pub history_entry_id: i64,
    pub final_version_id: String,
}

#[tauri::command]
#[specta::specta]
pub async fn list_report_versions(
    _app: AppHandle,
    report_versions_manager: State<
        '_,
        Arc<crate::managers::report_versions::ReportVersionsManager>,
    >,
    history_entry_id: i64,
) -> Result<Vec<ReportVersionSummary>, String> {
    report_versions_manager
        .list_report_versions(history_entry_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_report_version(
    _app: AppHandle,
    report_versions_manager: State<
        '_,
        Arc<crate::managers::report_versions::ReportVersionsManager>,
    >,
    version_id: String,
) -> Result<ReportVersion, String> {
    report_versions_manager
        .get_report_version(&version_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Report version not found".to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn create_report_version_from_llm(
    _app: AppHandle,
    report_versions_manager: State<
        '_,
        Arc<crate::managers::report_versions::ReportVersionsManager>,
    >,
    request: CreateReportVersionFromLlmRequest,
) -> Result<CreateReportVersionResponse, String> {
    let version_id = report_versions_manager
        .create_report_version_from_llm(
            request.history_entry_id,
            &request.content,
            request.source_type.unwrap_or(ReportVersionSourceType::Llm),
            request.metadata_json.as_deref(),
        )
        .map_err(|e| e.to_string())?;

    report_versions_manager
        .emit_report_versions_updated(request.history_entry_id)
        .map_err(|e| e.to_string())?;

    Ok(CreateReportVersionResponse { version_id })
}

#[tauri::command]
#[specta::specta]
pub async fn create_report_version_from_manual(
    _app: AppHandle,
    report_versions_manager: State<
        '_,
        Arc<crate::managers::report_versions::ReportVersionsManager>,
    >,
    request: CreateReportVersionFromManualRequest,
) -> Result<CreateReportVersionResponse, String> {
    let version_id = report_versions_manager
        .create_report_version_from_manual(
            request.history_entry_id,
            &request.content,
            request.metadata_json.as_deref(),
        )
        .map_err(|e| e.to_string())?;

    report_versions_manager
        .emit_report_versions_updated(request.history_entry_id)
        .map_err(|e| e.to_string())?;

    Ok(CreateReportVersionResponse { version_id })
}

#[tauri::command]
#[specta::specta]
pub async fn finalize_report_version(
    _app: AppHandle,
    report_versions_manager: State<
        '_,
        Arc<crate::managers::report_versions::ReportVersionsManager>,
    >,
    version_id: String,
) -> Result<CreateReportVersionResponse, String> {
    let final_version_id = report_versions_manager
        .finalize_report_version(&version_id)
        .map_err(|e| e.to_string())?;

    if let Some(version) = report_versions_manager
        .get_report_version(&final_version_id)
        .map_err(|e| e.to_string())?
    {
        report_versions_manager
            .emit_report_versions_updated(version.history_entry_id)
            .map_err(|e| e.to_string())?;
    }

    Ok(CreateReportVersionResponse {
        version_id: final_version_id,
    })
}

#[tauri::command]
#[specta::specta]
pub async fn submit_pass_on(
    app: AppHandle,
    report_versions_manager: State<
        '_,
        Arc<crate::managers::report_versions::ReportVersionsManager>,
    >,
    history_manager: State<'_, Arc<HistoryManager>>,
    request: SubmitPassOnRequest,
) -> Result<SubmitPassOnResponse, String> {
    let status = report_versions_manager
        .submit_pass_on(request.history_entry_id, &request.final_version_id)
        .map_err(|e| e.to_string())?;

    let report_version = report_versions_manager
        .get_report_version(&request.final_version_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Report version not found".to_string())?;

    if report_version.status != crate::managers::report_versions::ReportVersionStatus::Final {
        return Err("Pass-On requires a final report version".to_string());
    }

    if report_version.history_entry_id != request.history_entry_id {
        return Err("Final report version does not match history entry".to_string());
    }

    let settings = crate::settings::get_settings(&app);
    let officer_name = format!("{} {}", settings.rank.trim(), settings.username.trim(),)
        .trim()
        .to_string();
    let normalized_officer_name = if officer_name.is_empty() {
        "Officer".to_string()
    } else {
        officer_name
    };

    history_manager
        .mark_entry_passed_on(
            request.history_entry_id,
            &normalized_officer_name,
            &report_version.content,
            &request.final_version_id,
        )
        .await
        .map_err(|e| e.to_string())?;

    report_versions_manager
        .emit_pass_on_status_updated(
            request.history_entry_id,
            status.clone(),
            Some(request.final_version_id.clone()),
        )
        .map_err(|e| e.to_string())?;

    Ok(SubmitPassOnResponse { status })
}
