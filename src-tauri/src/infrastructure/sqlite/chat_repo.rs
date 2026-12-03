use crate::domain::chat::{ChatSession, StoredChatMessage};
use chrono::Utc;
use rusqlite::{params, Connection};

pub fn ensure_schema(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS chats (
            id TEXT PRIMARY KEY NOT NULL,
            title TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_chats_updated_at ON chats(updated_at DESC);

        CREATE TABLE IF NOT EXISTS chat_messages (
            id TEXT PRIMARY KEY NOT NULL,
            chat_id TEXT NOT NULL,
            role TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_chat_messages_chat_id ON chat_messages(chat_id, created_at ASC);
        ",
    )?;
    Ok(())
}

pub fn list_chats(conn: &Connection) -> Result<Vec<ChatSession>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, title, created_at, updated_at
         FROM chats
         ORDER BY updated_at DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(ChatSession {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_chat(conn: &Connection, chat_id: &str) -> Result<Option<ChatSession>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, title, created_at, updated_at FROM chats WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![chat_id])?;
    if let Some(row) = rows.next()? {
        Ok(Some(ChatSession {
            id: row.get(0)?,
            title: row.get(1)?,
            created_at: row.get(2)?,
            updated_at: row.get(3)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn create_chat(conn: &Connection, title: &str) -> Result<ChatSession, rusqlite::Error> {
    let now = Utc::now().to_rfc3339();
    let chat = ChatSession {
        id: uuid::Uuid::new_v4().to_string(),
        title: title.trim().to_string(),
        created_at: now.clone(),
        updated_at: now,
    };
    conn.execute(
        "INSERT INTO chats (id, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
        params![chat.id, chat.title, chat.created_at, chat.updated_at],
    )?;
    Ok(chat)
}

pub fn delete_chat(conn: &Connection, chat_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM chats WHERE id = ?1", params![chat_id])?;
    Ok(())
}

pub fn rename_chat(conn: &Connection, chat_id: &str, title: &str) -> Result<(), rusqlite::Error> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE chats SET title = ?1, updated_at = ?2 WHERE id = ?3",
        params![title.trim(), now, chat_id],
    )?;
    Ok(())
}

pub fn touch_chat(conn: &Connection, chat_id: &str) -> Result<(), rusqlite::Error> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE chats SET updated_at = ?1 WHERE id = ?2",
        params![now, chat_id],
    )?;
    Ok(())
}

pub fn list_messages(
    conn: &Connection,
    chat_id: &str,
) -> Result<Vec<StoredChatMessage>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, chat_id, role, content, created_at
         FROM chat_messages
         WHERE chat_id = ?1
         ORDER BY created_at ASC",
    )?;
    let rows = stmt
        .query_map(params![chat_id], |row| {
            Ok(StoredChatMessage {
                id: row.get(0)?,
                chat_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn insert_message(
    conn: &Connection,
    chat_id: &str,
    role: &str,
    content: &str,
) -> Result<StoredChatMessage, rusqlite::Error> {
    let message = StoredChatMessage {
        id: uuid::Uuid::new_v4().to_string(),
        chat_id: chat_id.to_string(),
        role: role.to_string(),
        content: content.to_string(),
        created_at: Utc::now().to_rfc3339(),
    };
    conn.execute(
        "INSERT INTO chat_messages (id, chat_id, role, content, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            message.id,
            message.chat_id,
            message.role,
            message.content,
            message.created_at
        ],
    )?;
    touch_chat(conn, chat_id)?;
    Ok(message)
}

pub fn count_messages(conn: &Connection, chat_id: &str) -> Result<i64, rusqlite::Error> {
    conn.query_row(
        "SELECT COUNT(*) FROM chat_messages WHERE chat_id = ?1",
        params![chat_id],
        |row| row.get(0),
    )
}
