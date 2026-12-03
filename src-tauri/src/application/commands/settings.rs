use crate::domain::settings::AppSettings;
use crate::infrastructure::sqlite;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let model = sqlite::get_setting(&conn, "model")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "GPT-4o".into());
    Ok(AppSettings { model })
}

#[tauri::command]
pub fn set_model(state: State<'_, AppState>, model: String) -> Result<AppSettings, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::set_setting(&conn, "model", model.trim()).map_err(|e| e.to_string())?;
    Ok(AppSettings {
        model: model.trim().to_string(),
    })
}
