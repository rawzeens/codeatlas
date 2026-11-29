use crate::commands::AppState;
use crate::errors::AppError;
use crate::graph::{build_file_graph, GraphData, GraphFilters};
use tauri::State;

#[tauri::command]
pub fn get_dependency_graph(
    state: State<'_, AppState>,
    repository_id: String,
    _filters: Option<GraphFilters>,
) -> Result<GraphData, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;
    build_file_graph(db.connection(), &repository_id)
}
