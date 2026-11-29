use crate::errors::AppError;
use crate::models::RepositorySummary;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

pub fn list_repositories(conn: &Connection) -> Result<Vec<RepositorySummary>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT
            r.id,
            r.name,
            r.root_path,
            r.created_at,
            r.last_scanned_at,
            COALESCE((SELECT COUNT(*) FROM files f WHERE f.repository_id = r.id), 0) AS file_count,
            COALESCE((SELECT COUNT(*) FROM diagnostics d WHERE d.repository_id = r.id), 0) AS warning_count
         FROM repositories r
         ORDER BY COALESCE(r.last_scanned_at, r.created_at) DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        let created_at: String = row.get(3)?;
        let last_scanned_at: Option<String> = row.get(4)?;
        Ok(RepositorySummary {
            id: row.get(0)?,
            name: row.get(1)?,
            root_path: row.get(2)?,
            created_at: parse_time(&created_at),
            last_scanned_at: last_scanned_at.as_deref().map(parse_time),
            file_count: row.get(5)?,
            warning_count: row.get(6)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

pub fn add_repository(
    conn: &Connection,
    name: &str,
    root_path: &str,
) -> Result<RepositorySummary, AppError> {
    if let Some(existing) = find_by_root_path(conn, root_path)? {
        return Ok(existing);
    }

    let id = Uuid::new_v4().to_string();
    let created_at = Utc::now();
    conn.execute(
        "INSERT INTO repositories (id, name, root_path, created_at, schema_version)
         VALUES (?1, ?2, ?3, ?4, 1)",
        params![id, name, root_path, created_at.to_rfc3339()],
    )?;

    Ok(RepositorySummary {
        id,
        name: name.to_string(),
        root_path: root_path.to_string(),
        created_at,
        last_scanned_at: None,
        file_count: 0,
        warning_count: 0,
    })
}

pub fn remove_repository(conn: &Connection, repository_id: &str) -> Result<(), AppError> {
    let changed = conn.execute(
        "DELETE FROM repositories WHERE id = ?1",
        params![repository_id],
    )?;
    if changed == 0 {
        return Err(AppError::InvalidRepository(
            "Repository index was not found.".into(),
        ));
    }
    Ok(())
}

fn find_by_root_path(
    conn: &Connection,
    root_path: &str,
) -> Result<Option<RepositorySummary>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT
            r.id,
            r.name,
            r.root_path,
            r.created_at,
            r.last_scanned_at,
            COALESCE((SELECT COUNT(*) FROM files f WHERE f.repository_id = r.id), 0) AS file_count,
            COALESCE((SELECT COUNT(*) FROM diagnostics d WHERE d.repository_id = r.id), 0) AS warning_count
         FROM repositories r
         WHERE r.root_path = ?1",
    )?;

    let item = stmt
        .query_row(params![root_path], |row| {
            let created_at: String = row.get(3)?;
            let last_scanned_at: Option<String> = row.get(4)?;
            Ok(RepositorySummary {
                id: row.get(0)?,
                name: row.get(1)?,
                root_path: row.get(2)?,
                created_at: parse_time(&created_at),
                last_scanned_at: last_scanned_at.as_deref().map(parse_time),
                file_count: row.get(5)?,
                warning_count: row.get(6)?,
            })
        })
        .optional()?;

    Ok(item)
}

fn parse_time(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}
