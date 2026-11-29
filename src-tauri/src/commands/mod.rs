mod cancel_scan;
mod graph;
mod overview;
mod scan_repository;
mod select_repository;

pub use cancel_scan::cancel_scan;
pub use graph::get_dependency_graph;
pub use overview::get_repository_overview;
pub use scan_repository::{scan_repository, ScanRegistry};
pub use select_repository::select_repository;

use crate::database::{default_database_path, Database};
use crate::errors::AppError;
use crate::models::{AppInfo, DatabaseStatus, RepositorySummary};
use crate::repositories::{
    add_repository as persist_repository, list_repositories as load_repositories,
    remove_repository as delete_repository, validate_repository_path,
};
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

#[tauri::command]
pub fn list_repositories(state: State<'_, AppState>) -> Result<Vec<RepositorySummary>, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;
    load_repositories(db.connection())
}

#[tauri::command]
pub fn add_repository(
    state: State<'_, AppState>,
    path: String,
) -> Result<RepositorySummary, AppError> {
    let validated = validate_repository_path(&path)?;
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;

    persist_repository(
        db.connection(),
        &validated.name,
        &validated.canonical_root.display().to_string(),
    )
}

#[tauri::command]
pub fn remove_repository(state: State<'_, AppState>, repository_id: String) -> Result<(), AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;
    delete_repository(db.connection(), &repository_id)
}
