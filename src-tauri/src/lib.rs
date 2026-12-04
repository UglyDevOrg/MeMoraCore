mod application;
mod domain;
mod infrastructure;
mod state;

use application::commands::{
    add_memory, ask_memory, chat_memory, clear_provider, create_chat, delete_chat,
    get_active_provider, get_chat_messages, get_settings, list_chats, list_memory,
    list_provider_models, list_providers, memory_graph, mock_memory_graph,
    prepare_chat_attachments, save_provider, set_active_provider, set_model, test_provider,
};
use state::AppState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir().expect("app data dir");
            std::fs::create_dir_all(&data_dir).expect("create app data dir");
            let db_path = data_dir.join("memora.db");
            let conn = infrastructure::sqlite::open(&db_path).expect("open sqlite database");
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_model,
            list_memory,
            add_memory,
            ask_memory,
            chat_memory,
            prepare_chat_attachments,
            list_chats,
            create_chat,
            delete_chat,
            get_chat_messages,
            list_providers,
            get_active_provider,
            save_provider,
            clear_provider,
            set_active_provider,
            test_provider,
            list_provider_models,
            mock_memory_graph,
            memory_graph
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
