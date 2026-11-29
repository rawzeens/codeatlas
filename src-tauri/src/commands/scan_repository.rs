use crate::commands::AppState;
use crate::database::Database;
use crate::errors::AppError;
use crate::scanner::cancel::CancelFlag;
use crate::scanner::options::ScanOptions;
use crate::scanner::runner::run_discovery_scan;
use crate::scanner::summary::ScanSummary;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, State};

pub struct ScanRegistry {
    pub active: Mutex<HashMap<String, CancelFlag>>,
}

impl Default for ScanRegistry {
    fn default() -> Self {
        Self {
            active: Mutex::new(HashMap::new()),
        }
    }
}

#[tauri::command]
pub async fn scan_repository(
    app: AppHandle,
    state: State<'_, AppState>,
    scans: State<'_, ScanRegistry>,
    repository_id: String,
    options: Option<ScanOptions>,
) -> Result<ScanSummary, AppError> {
    let options = options.unwrap_or_default();
    let cancel = CancelFlag::new();

    {
        let mut active = scans
            .active
            .lock()
            .map_err(|_| AppError::Internal("Scan registry lock poisoned.".into()))?;
        if active.contains_key(&repository_id) {
            return Err(AppError::InvalidRepository(
                "This repository is already being scanned.".into(),
            ));
        }
        active.insert(repository_id.clone(), cancel.clone());
    }

    let (db_path, root_path) = {
        let db = state
            .db
            .lock()
            .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;
        let root_path: String = db.connection().query_row(
            "SELECT root_path FROM repositories WHERE id = ?1",
            rusqlite::params![repository_id],
            |row| row.get(0),
        )?;
        (db.path().to_path_buf(), PathBuf::from(root_path))
    };

    let scan_repository_id = repository_id.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let db = Database::open(db_path)?;
        run_discovery_scan(
            &app,
            db.connection(),
            &scan_repository_id,
            &root_path,
            &options,
            &cancel,
        )
    })
    .await
    .map_err(|err| AppError::Internal(format!("Scan task failed: {err}")))?;

    let mut active = scans
        .active
        .lock()
        .map_err(|_| AppError::Internal("Scan registry lock poisoned.".into()))?;
    active.remove(&repository_id);

    result
}
