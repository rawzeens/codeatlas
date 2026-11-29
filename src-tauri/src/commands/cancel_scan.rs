use crate::commands::scan_repository::ScanRegistry;
use crate::errors::AppError;
use tauri::State;

#[tauri::command]
pub fn cancel_scan(
    scans: State<'_, ScanRegistry>,
    repository_id: String,
) -> Result<(), AppError> {
    let active = scans
        .active
        .lock()
        .map_err(|_| AppError::Internal("Scan registry lock poisoned.".into()))?;

    if let Some(flag) = active.get(&repository_id) {
        flag.request();
        Ok(())
    } else {
        Err(AppError::ScanCancelled)
    }
}
