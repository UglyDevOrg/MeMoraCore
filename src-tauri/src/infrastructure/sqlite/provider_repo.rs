use crate::domain::provider::{find_meta, ProviderConfig};
use rusqlite::{params, Connection};

pub fn ensure_schema(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS provider_configs (
            provider_id TEXT PRIMARY KEY NOT NULL,
            api_key TEXT NOT NULL DEFAULT '',
            base_url TEXT NOT NULL DEFAULT '',
            model TEXT NOT NULL DEFAULT '',
            enabled INTEGER NOT NULL DEFAULT 0
        );
        UPDATE provider_configs
        SET model = 'openai/gpt-oss-120b'
        WHERE provider_id = 'groq' AND model = 'llama-3.3-70b-versatile';
        UPDATE provider_configs
        SET model = 'openai/gpt-oss-20b'
        WHERE provider_id = 'groq' AND model = 'llama-3.1-8b-instant';
        ",
    )?;
    Ok(())
}

pub fn get_config(conn: &Connection, provider_id: &str) -> Result<ProviderConfig, rusqlite::Error> {
    let meta = find_meta(provider_id);
    let mut stmt = conn.prepare(
        "SELECT provider_id, api_key, base_url, model, enabled
         FROM provider_configs WHERE provider_id = ?1",
    )?;
    let mut rows = stmt.query(params![provider_id])?;
    if let Some(row) = rows.next()? {
        return Ok(ProviderConfig {
            provider_id: row.get(0)?,
            api_key: row.get(1)?,
            base_url: row.get(2)?,
            model: row.get(3)?,
            enabled: row.get::<_, i64>(4)? != 0,
        });
    }

    Ok(ProviderConfig {
        provider_id: provider_id.to_string(),
        api_key: String::new(),
        base_url: meta
            .as_ref()
            .map(|m| m.default_base_url.clone())
            .unwrap_or_default(),
        model: meta
            .as_ref()
            .map(|m| m.default_model.clone())
            .unwrap_or_default(),
        enabled: false,
    })
}

pub fn upsert_config(conn: &Connection, config: &ProviderConfig) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO provider_configs (provider_id, api_key, base_url, model, enabled)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(provider_id) DO UPDATE SET
           api_key = excluded.api_key,
           base_url = excluded.base_url,
           model = excluded.model,
           enabled = excluded.enabled",
        params![
            config.provider_id,
            config.api_key,
            config.base_url,
            config.model,
            if config.enabled { 1 } else { 0 }
        ],
    )?;
    Ok(())
}

pub fn list_configs(conn: &Connection) -> Result<Vec<ProviderConfig>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT provider_id, api_key, base_url, model, enabled FROM provider_configs",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(ProviderConfig {
                provider_id: row.get(0)?,
                api_key: row.get(1)?,
                base_url: row.get(2)?,
                model: row.get(3)?,
                enabled: row.get::<_, i64>(4)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_active_provider_id(conn: &Connection) -> Result<Option<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = 'active_provider'")?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        let value: String = row.get(0)?;
        if value.is_empty() {
            Ok(None)
        } else {
            Ok(Some(value))
        }
    } else {
        Ok(None)
    }
}

pub fn set_active_provider_id(conn: &Connection, provider_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('active_provider', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![provider_id],
    )?;
    Ok(())
}

pub fn clear_active_provider_id(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('active_provider', '')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )?;
    Ok(())
}

pub fn delete_config(conn: &Connection, provider_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM provider_configs WHERE provider_id = ?1",
        params![provider_id],
    )?;
    Ok(())
}
