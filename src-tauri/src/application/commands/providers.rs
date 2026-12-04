use crate::domain::provider::{
    catalog, find_meta, is_configured, ActiveProviderInfo, ProviderConfig, ProviderStatus,
    ProviderTestResult, SaveProviderInput,
};
use crate::infrastructure::{llm, sqlite};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn list_providers(state: State<'_, AppState>) -> Result<Vec<ProviderStatus>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let active = sqlite::get_active_provider_id(&conn).map_err(|e| e.to_string())?;
    let saved = sqlite::list_configs(&conn).map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for meta in catalog() {
        let config = saved
            .iter()
            .find(|c| c.provider_id == meta.id)
            .cloned()
            .unwrap_or_else(|| ProviderConfig {
                provider_id: meta.id.clone(),
                api_key: String::new(),
                base_url: meta.default_base_url.clone(),
                model: meta.default_model.clone(),
                enabled: false,
            });

        let configured = is_configured(&meta, &config);

        out.push(ProviderStatus {
            is_active: active.as_deref() == Some(meta.id.as_str()),
            configured,
            meta,
            config,
        });
    }
    Ok(out)
}

#[tauri::command]
pub fn get_active_provider(state: State<'_, AppState>) -> Result<ActiveProviderInfo, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let active_id = sqlite::get_active_provider_id(&conn).map_err(|e| e.to_string())?;
    let Some(id) = active_id else {
        return Ok(ActiveProviderInfo {
            provider_id: None,
            provider_name: None,
            model: None,
            configured: false,
        });
    };
    let meta = find_meta(&id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
    let config = sqlite::get_config(&conn, &id).map_err(|e| e.to_string())?;
    let configured = is_configured(&meta, &config);
    Ok(ActiveProviderInfo {
        provider_id: Some(id),
        provider_name: Some(meta.name),
        model: Some(if config.model.trim().is_empty() {
            meta.default_model
        } else {
            config.model
        }),
        configured,
    })
}

#[tauri::command]
pub fn save_provider(
    state: State<'_, AppState>,
    input: SaveProviderInput,
) -> Result<ProviderStatus, String> {
    let meta = find_meta(&input.provider_id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
    let config = ProviderConfig {
        provider_id: input.provider_id.clone(),
        api_key: input.api_key,
        base_url: if input.base_url.trim().is_empty() {
            meta.default_base_url.clone()
        } else {
            input.base_url.trim().to_string()
        },
        model: if input.model.trim().is_empty() {
            meta.default_model.clone()
        } else {
            input.model.trim().to_string()
        },
        enabled: input.enabled,
    };

    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        sqlite::upsert_config(&conn, &config).map_err(|e| e.to_string())?;
        if input.set_active {
            sqlite::set_active_provider_id(&conn, &input.provider_id).map_err(|e| e.to_string())?;
        }
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let active = sqlite::get_active_provider_id(&conn).map_err(|e| e.to_string())?;
    let configured = is_configured(&meta, &config);

    Ok(ProviderStatus {
        is_active: active.as_deref() == Some(meta.id.as_str()),
        configured,
        meta,
        config,
    })
}

#[tauri::command]
pub fn set_active_provider(state: State<'_, AppState>, provider_id: String) -> Result<(), String> {
    find_meta(&provider_id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::set_active_provider_id(&conn, &provider_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_provider(state: State<'_, AppState>, provider_id: String) -> Result<(), String> {
    find_meta(&provider_id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    sqlite::delete_config(&conn, &provider_id).map_err(|e| e.to_string())?;
    let active = sqlite::get_active_provider_id(&conn).map_err(|e| e.to_string())?;
    if active.as_deref() == Some(provider_id.as_str()) {
        sqlite::clear_active_provider_id(&conn).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn test_provider(
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<ProviderTestResult, String> {
    let (meta, config) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let meta = find_meta(&provider_id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
        let config = sqlite::get_config(&conn, &provider_id).map_err(|e| e.to_string())?;
        (meta, config)
    };
    llm::chat_ping(&meta, &config).await
}

#[tauri::command]
pub async fn list_provider_models(
    state: State<'_, AppState>,
    provider_id: String,
    api_key: Option<String>,
    base_url: Option<String>,
) -> Result<Vec<String>, String> {
    let (meta, mut config) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let meta = find_meta(&provider_id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
        let config = sqlite::get_config(&conn, &provider_id).map_err(|e| e.to_string())?;
        (meta, config)
    };
    if let Some(key) = api_key {
        config.api_key = key;
    }
    if let Some(url) = base_url {
        config.base_url = url;
    }
    llm::list_models(&meta, &config).await
}
