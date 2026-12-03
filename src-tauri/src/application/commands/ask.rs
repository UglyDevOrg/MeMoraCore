use crate::domain::memory::{AskResult, ChatMessage, ChatResult};
use crate::domain::provider::find_meta;
use crate::infrastructure::{llm, sqlite};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn ask_memory(state: State<'_, AppState>, query: String) -> Result<AskResult, String> {
    let query = query.trim().to_string();
    if query.is_empty() {
        return Err("Введите запрос к памяти.".into());
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let items = sqlite::search_items(&conn, &query).map_err(|e| e.to_string())?;

    let answer = if items.is_empty() {
        format!("Ничего не нашлось по «{query}».")
    } else {
        format!("Найдено записей: {}.", items.len())
    };

    Ok(AskResult {
        query,
        answer,
        items,
    })
}

#[tauri::command]
pub async fn chat_memory(
    state: State<'_, AppState>,
    chat_id: String,
    message: String,
) -> Result<ChatResult, String> {
    let message = message.trim().to_string();
    if message.is_empty() {
        return Err("Введите сообщение.".into());
    }
    if chat_id.trim().is_empty() {
        return Err("Чат не выбран.".into());
    }

    let (meta, config, items, history, count_before, current_title) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let chat = sqlite::get_chat(&conn, &chat_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Чат не найден.".to_string())?;

        let active_id = sqlite::get_active_provider_id(&conn)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Сначала выбери активного провайдера в настройках API.".to_string())?;
        let meta = find_meta(&active_id).ok_or_else(|| "Неизвестный провайдер.".to_string())?;
        let config = sqlite::get_config(&conn, &active_id).map_err(|e| e.to_string())?;
        if meta.key_required && config.api_key.trim().is_empty() {
            return Err("У активного провайдера нет API-ключа.".into());
        }

        let count_before = sqlite::count_messages(&conn, &chat_id).map_err(|e| e.to_string())?;
        if count_before == 0 {
            let provisional: String = message.chars().take(48).collect();
            sqlite::rename_chat(&conn, &chat_id, &provisional).map_err(|e| e.to_string())?;
        }
        sqlite::insert_message(&conn, &chat_id, "user", &message).map_err(|e| e.to_string())?;

        let stored = sqlite::list_messages(&conn, &chat_id).map_err(|e| e.to_string())?;
        let history: Vec<ChatMessage> = stored
            .into_iter()
            .filter(|m| m.role == "user" || m.role == "assistant")
            .map(|m| ChatMessage {
                role: m.role,
                content: m.content,
            })
            .collect();

        let mut items = sqlite::search_items(&conn, &message).map_err(|e| e.to_string())?;
        if items.len() < 4 {
            let recent = sqlite::list_items(&conn, None).map_err(|e| e.to_string())?;
            for item in recent.into_iter().take(8) {
                if !items.iter().any(|existing| existing.id == item.id) {
                    items.push(item);
                }
                if items.len() >= 8 {
                    break;
                }
            }
        }
        if items.len() > 8 {
            items.truncate(8);
        }

        (meta, config, items, history, count_before, chat.title)
    };

    let context = if items.is_empty() {
        "В памяти пользователя пока нет записей.".to_string()
    } else {
        items
            .iter()
            .map(|item| {
                let body: String = item.body.chars().take(600).collect();
                format!(
                    "- [{}] {} ({})\n  {}",
                    item.kind, item.title, item.created_at, body
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    let system = format!(
        "Ты личный ассистент. У тебя есть доступ к локальной памяти пользователя.\n\
         Используй записи только если они реально помогают ответить на текущий вопрос.\n\
         Не предлагай случайные темы из памяти и не упоминай название приложения.\n\
         Если в памяти нет нужного — скажи об этом прямо.\n\
         Отвечай на языке пользователя.\n\n\
         Память:\n{context}"
    );

    let mut messages = Vec::with_capacity(history.len() + 1);
    messages.push(ChatMessage {
        role: "system".into(),
        content: system,
    });
    messages.extend(history);

    let answer = match llm::chat_completion(&meta, &config, &messages).await {
        Ok(answer) => answer,
        Err(err) => {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            let _ = rollback_last_user(&conn, &chat_id);
            return Err(err);
        }
    };

    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        sqlite::insert_message(&conn, &chat_id, "assistant", &answer).map_err(|e| e.to_string())?;
    }

    let should_smart_title = count_before == 0 || (count_before == 4 && current_title != "Новый чат");
    if should_smart_title {
        if let Ok(title) = suggest_chat_title(&meta, &config, &message, &answer).await {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            let _ = sqlite::rename_chat(&conn, &chat_id, &title);
        }
    }

    Ok(ChatResult { answer, items })
}

async fn suggest_chat_title(
    meta: &crate::domain::provider::ProviderMeta,
    config: &crate::domain::provider::ProviderConfig,
    user_message: &str,
    assistant_message: &str,
) -> Result<String, String> {
    let user_snip: String = user_message.chars().take(240).collect();
    let assistant_snip: String = assistant_message.chars().take(240).collect();
    let messages = vec![
        ChatMessage {
            role: "system".into(),
            content: "Придумай короткое название чата на языке пользователя: 2-6 слов, без кавычек и точки. Только название.".into(),
        },
        ChatMessage {
            role: "user".into(),
            content: format!("Пользователь: {user_snip}\nАссистент: {assistant_snip}"),
        },
    ];
    let raw = llm::chat_completion(meta, config, &messages).await?;
    let cleaned = raw
        .trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == '«' || c == '»' || c == '.')
        .chars()
        .take(64)
        .collect::<String>()
        .trim()
        .to_string();
    if cleaned.is_empty() {
        Err("empty title".into())
    } else {
        Ok(cleaned)
    }
}

fn rollback_last_user(conn: &rusqlite::Connection, chat_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM chat_messages
         WHERE id = (
           SELECT id FROM chat_messages
           WHERE chat_id = ?1 AND role = 'user'
           ORDER BY created_at DESC
           LIMIT 1
         )",
        rusqlite::params![chat_id],
    )?;
    Ok(())
}
