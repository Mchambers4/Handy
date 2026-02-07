use crate::managers::notes::{Note, NotesManager};
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
#[specta::specta]
pub async fn list_notes(
    _app: AppHandle,
    notes_manager: State<'_, Arc<NotesManager>>,
) -> Result<Vec<Note>, String> {
    notes_manager
        .list_notes()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn create_note(
    _app: AppHandle,
    notes_manager: State<'_, Arc<NotesManager>>,
    body: String,
    title: Option<String>,
) -> Result<Note, String> {
    notes_manager
        .create_note(body, title)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn get_note(
    _app: AppHandle,
    notes_manager: State<'_, Arc<NotesManager>>,
    id: String,
) -> Result<Note, String> {
    notes_manager
        .get_note(id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Note not found".to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn update_note(
    _app: AppHandle,
    notes_manager: State<'_, Arc<NotesManager>>,
    id: String,
    body: String,
    title: Option<String>,
) -> Result<Note, String> {
    notes_manager
        .update_note(id, body, title)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Note not found".to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn delete_note(
    _app: AppHandle,
    notes_manager: State<'_, Arc<NotesManager>>,
    id: String,
) -> Result<(), String> {
    let deleted = notes_manager
        .delete_note(id)
        .await
        .map_err(|e| e.to_string())?;

    if deleted {
        Ok(())
    } else {
        Err("Note not found".to_string())
    }
}

#[tauri::command]
#[specta::specta]
pub async fn retry_note_sync(
    _app: AppHandle,
    notes_manager: State<'_, Arc<NotesManager>>,
    id: String,
) -> Result<(), String> {
    notes_manager
        .retry_sync(id)
        .await
        .map_err(|e| e.to_string())
}
