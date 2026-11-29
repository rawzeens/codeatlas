use crate::errors::AppError;

/// Opens the native folder picker and returns the selected path.
#[tauri::command]
pub fn select_repository() -> Result<Option<String>, AppError> {
    let folder = rfd::FileDialog::new()
        .set_title("Open Repository")
        .pick_folder();

    Ok(folder.map(|path| path.display().to_string()))
}
