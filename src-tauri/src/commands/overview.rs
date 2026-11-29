use crate::commands::AppState;
use crate::errors::AppError;
use crate::models::{LanguageCount, LargestFile, RepositoryOverview, RepositorySummary};
use crate::repositories::list_repositories;
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn get_repository_overview(
    state: State<'_, AppState>,
    repository_id: String,
) -> Result<RepositoryOverview, AppError> {
    let db = state
        .db
        .lock()
        .map_err(|_| AppError::Internal("Database lock poisoned.".into()))?;
    let conn = db.connection();

    let summary = list_repositories(conn)?
        .into_iter()
        .find(|item| item.id == repository_id)
        .ok_or_else(|| AppError::InvalidRepository("Repository was not found.".into()))?;

    load_overview(conn, summary)
}

pub fn load_overview(
    conn: &rusqlite::Connection,
    summary: RepositorySummary,
) -> Result<RepositoryOverview, AppError> {
    let mut language_stmt = conn.prepare(
        "SELECT language, COUNT(*) FROM files WHERE repository_id = ?1 GROUP BY language ORDER BY COUNT(*) DESC",
    )?;
    let language_breakdown = language_stmt
        .query_map(params![summary.id], |row| {
            Ok(LanguageCount {
                language: row.get(0)?,
                file_count: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut largest_stmt = conn.prepare(
        "SELECT relative_path, line_count FROM files
         WHERE repository_id = ?1
         ORDER BY line_count DESC
         LIMIT 8",
    )?;
    let largest_files = largest_stmt
        .query_map(params![summary.id], |row| {
            Ok(LargestFile {
                relative_path: row.get(0)?,
                line_count: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let internal_dependency_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM dependencies d
         INNER JOIN files f ON f.id = d.source_file_id
         WHERE f.repository_id = ?1",
        params![summary.id],
        |row| row.get(0),
    )?;

    let parse_failure_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM files WHERE repository_id = ?1 AND parse_status = 'failed'",
        params![summary.id],
        |row| row.get(0),
    )?;

    let loc: i64 = conn.query_row(
        "SELECT COALESCE(SUM(line_count), 0) FROM files WHERE repository_id = ?1",
        params![summary.id],
        |row| row.get(0),
    )?;

    Ok(RepositoryOverview {
        summary,
        lines_of_code: loc,
        language_breakdown,
        largest_files,
        internal_dependency_count,
        parse_failure_count,
    })
}
