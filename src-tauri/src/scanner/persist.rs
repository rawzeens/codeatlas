use crate::errors::AppError;
use crate::scanner::discover::DiscoveredFile;
use rusqlite::{params, Connection};
use uuid::Uuid;

/// Replace file records for a repository with the latest discovery results.
/// Callers should wrap this in a transaction when combining with other writes.
pub fn replace_discovered_files(
    conn: &Connection,
    repository_id: &str,
    files: &[DiscoveredFile],
) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM files WHERE repository_id = ?1",
        params![repository_id],
    )?;

    for file in files {
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO files (
                id, repository_id, relative_path, language, content_hash,
                byte_size, line_count, modified_at, parse_status
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'pending')",
            params![
                id,
                repository_id,
                file.relative_path,
                file.language,
                file.content_hash,
                file.byte_size as i64,
                file.line_count,
                file.modified_at.to_rfc3339(),
            ],
        )?;
    }

    Ok(())
}
