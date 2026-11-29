use crate::errors::AppError;
use crate::scanner::discover::DiscoveredFile;
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileSyncStats {
    pub added: u32,
    pub updated: u32,
    pub unchanged: u32,
    pub removed: u32,
    pub pending_parse_ids: Vec<String>,
}

/// Incrementally sync discovered files. Unchanged hashes keep their rows.
/// Deleted files are removed. Cancel/failure callers should not invoke this.
pub fn sync_discovered_files(
    conn: &Connection,
    repository_id: &str,
    files: &[DiscoveredFile],
) -> Result<FileSyncStats, AppError> {
    let existing = load_existing(conn, repository_id)?;
    let mut stats = FileSyncStats::default();
    let mut seen = HashSet::new();

    for file in files {
        seen.insert(file.relative_path.clone());
        match existing.get(&file.relative_path) {
            Some((_id, hash)) if hash == &file.content_hash => {
                stats.unchanged += 1;
            }
            Some((id, _)) => {
                conn.execute(
                    "UPDATE files
                     SET language = ?1,
                         content_hash = ?2,
                         byte_size = ?3,
                         line_count = ?4,
                         modified_at = ?5,
                         parse_status = 'pending',
                         parse_error = NULL
                     WHERE id = ?6",
                    params![
                        file.language,
                        file.content_hash,
                        file.byte_size as i64,
                        file.line_count,
                        file.modified_at.to_rfc3339(),
                        id,
                    ],
                )?;
                conn.execute("DELETE FROM symbols WHERE file_id = ?1", params![id])?;
                conn.execute(
                    "DELETE FROM dependencies WHERE source_file_id = ?1",
                    params![id],
                )?;
                stats.updated += 1;
                stats.pending_parse_ids.push(id.clone());
            }
            None => {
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
                stats.added += 1;
                stats.pending_parse_ids.push(id);
            }
        }
    }

    for (path, (id, _)) in existing {
        if !seen.contains(&path) {
            conn.execute("DELETE FROM files WHERE id = ?1", params![id])?;
            stats.removed += 1;
        }
    }

    Ok(stats)
}

fn load_existing(
    conn: &Connection,
    repository_id: &str,
) -> Result<HashMap<String, (String, String)>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, relative_path, content_hash FROM files WHERE repository_id = ?1",
    )?;
    let rows = stmt.query_map(params![repository_id], |row| {
        Ok((
            row.get::<_, String>(1)?,
            (row.get::<_, String>(0)?, row.get::<_, String>(2)?),
        ))
    })?;

    let mut map = HashMap::new();
    for row in rows {
        let (path, value) = row?;
        map.insert(path, value);
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;
    use chrono::Utc;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn sample(path: &str, hash: &str) -> DiscoveredFile {
        DiscoveredFile {
            relative_path: path.into(),
            absolute_path: PathBuf::from(path),
            language: "typescript".into(),
            content_hash: hash.into(),
            byte_size: 12,
            line_count: 3,
            modified_at: Utc::now(),
        }
    }

    #[test]
    fn incremental_sync_adds_updates_and_removes() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("t.db")).unwrap();
        db.connection()
            .execute(
                "INSERT INTO repositories (id, name, root_path, created_at, schema_version)
                 VALUES ('r1', 'demo', '/tmp/demo', datetime('now'), 1)",
                [],
            )
            .unwrap();

        let first = sync_discovered_files(
            db.connection(),
            "r1",
            &[sample("src/a.ts", "aaa"), sample("src/b.ts", "bbb")],
        )
        .unwrap();
        assert_eq!(first.added, 2);
        assert_eq!(first.unchanged, 0);

        let second = sync_discovered_files(
            db.connection(),
            "r1",
            &[sample("src/a.ts", "aaa"), sample("src/c.ts", "ccc")],
        )
        .unwrap();
        assert_eq!(second.unchanged, 1);
        assert_eq!(second.added, 1);
        assert_eq!(second.removed, 1);

        let count: i64 = db
            .connection()
            .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 2);
    }
}
