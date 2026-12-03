use crate::domain::chat::{ChatSession, StoredChatMessage};
use crate::infrastructure::sqlite;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn list_chats(state: State<'_, AppState>) -> Result<Vec<ChatSession>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::list_chats(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_chat(state: State<'_, AppState>) -> Result<ChatSession, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::create_chat(&conn, "Новый чат").map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_chat(state: State<'_, AppState>, chat_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    if sqlite::get_chat(&conn, &chat_id)
        .map_err(|e| e.to_string())?
        .is_none()
    {
        return Err("Чат не найден.".into());
    }
    sqlite::delete_chat(&conn, &chat_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_chat_messages(
    state: State<'_, AppState>,
    chat_id: String,
) -> Result<Vec<StoredChatMessage>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    if sqlite::get_chat(&conn, &chat_id)
        .map_err(|e| e.to_string())?
        .is_none()
    {
        return Err("Чат не найден.".into());
    }
    sqlite::list_messages(&conn, &chat_id).map_err(|e| e.to_string())
}
