use crate::domain::memory::{MemoryItem, NewMemoryItem};
use crate::infrastructure::sqlite;
use crate::state::AppState;
use chrono::Utc;
use tauri::State;

#[tauri::command]
pub fn list_memory(
    state: State<'_, AppState>,
    kind: Option<String>,
) -> Result<Vec<MemoryItem>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::list_items(&conn, kind.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_memory(state: State<'_, AppState>, item: NewMemoryItem) -> Result<MemoryItem, String> {
    let memory = MemoryItem {
        id: uuid::Uuid::new_v4().to_string(),
        kind: item.kind,
        title: item.title,
        body: item.body,
        created_at: Utc::now().to_rfc3339(),
        related: item.related,
    };
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::insert_item(&conn, &memory).map_err(|e| e.to_string())?;
    Ok(memory)
}
