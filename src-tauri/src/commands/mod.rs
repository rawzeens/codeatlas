use crate::database::{default_database_path, Database};
use crate::errors::AppError;
use crate::models::{AppInfo, DatabaseStatus};
use std::sync::Mutex;
use tauri::State;

pub struct AppState {
    pub db: Mutex<Database>,
}

impl AppState {
    pub fn new() -> Result<Self, AppError> {
        let path = default_database_path()?;
        let db = Database::open(path)?;
        Ok(Self {
            db: Mutex::new(db),
        })
    }
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: "CodeAtlas".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        offline: true,
    }
}

#[tauri::command]
pub fn get_database_status(state: State<'_, AppState>) -> Result<DatabaseStatus, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;

    Ok(DatabaseStatus {
        path: db.path().display().to_string(),
        migration_version: db.migration_version()?,
        repository_count: db.repository_count()?,
    })
}
