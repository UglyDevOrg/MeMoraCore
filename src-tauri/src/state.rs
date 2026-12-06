use crate::infrastructure::storage::AppPaths;
use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub paths: AppPaths,
}
