use crate::domain::memory::MemoryItem;
use rusqlite::{params, Connection};

pub fn insert_item(conn: &Connection, item: &MemoryItem) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO memory_items (id, kind, title, body, created_at, related)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            item.id,
            item.kind,
            item.title,
            item.body,
            item.created_at,
            item.related
        ],
    )?;
    Ok(())
}

pub fn list_items(
    conn: &Connection,
    kind: Option<&str>,
) -> Result<Vec<MemoryItem>, rusqlite::Error> {
    if let Some(kind) = kind.filter(|k| !k.is_empty() && *k != "all") {
        let mut stmt = conn.prepare(
            "SELECT id, kind, title, body, created_at, related
             FROM memory_items
             WHERE kind = ?1
             ORDER BY created_at DESC",
        )?;
        let rows = stmt
            .query_map(params![kind], map_item)?
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(rows);
    }

    let mut stmt = conn.prepare(
        "SELECT id, kind, title, body, created_at, related
         FROM memory_items
         ORDER BY created_at DESC",
    )?;
    let rows = stmt
        .query_map([], map_item)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn search_items(conn: &Connection, query: &str) -> Result<Vec<MemoryItem>, rusqlite::Error> {
    let q = format!("%{}%", query.trim());
    let mut stmt = conn.prepare(
        "SELECT id, kind, title, body, created_at, related
         FROM memory_items
         WHERE title LIKE ?1 COLLATE NOCASE
            OR body LIKE ?1 COLLATE NOCASE
            OR related LIKE ?1 COLLATE NOCASE
         ORDER BY created_at DESC
         LIMIT 20",
    )?;
    let rows = stmt
        .query_map(params![q], map_item)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn map_item(row: &rusqlite::Row<'_>) -> Result<MemoryItem, rusqlite::Error> {
    Ok(MemoryItem {
        id: row.get(0)?,
        kind: row.get(1)?,
        title: row.get(2)?,
        body: row.get(3)?,
        created_at: row.get(4)?,
        related: row.get(5)?,
    })
}
