use crate::errors::AppError;
use rusqlite::{Connection, OptionalExtension};
use std::fs;
use std::path::{Path, PathBuf};

const CURRENT_MIGRATION: i64 = 1;
const INITIAL_MIGRATION_SQL: &str = include_str!("../../migrations/001_initial.sql");

pub struct Database {
    path: PathBuf,
    conn: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AppError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&path)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;",
        )?;

        let mut db = Self { path, conn };
        db.migrate()?;
        Ok(db)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    pub fn migrate(&mut self) -> Result<(), AppError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );",
        )?;

        let current: Option<i64> = self
            .conn
            .query_row(
                "SELECT MAX(version) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten();

        let current = current.unwrap_or(0);
        if current < 1 {
            self.conn.execute_batch(INITIAL_MIGRATION_SQL)?;
            self.conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
                [CURRENT_MIGRATION],
            )?;
        }

        Ok(())
    }

    pub fn migration_version(&self) -> Result<i64, AppError> {
        let version: Option<i64> = self
            .conn
            .query_row(
                "SELECT MAX(version) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        Ok(version.unwrap_or(0))
    }

    pub fn repository_count(&self) -> Result<i64, AppError> {
        let count = self
            .conn
            .query_row("SELECT COUNT(*) FROM repositories", [], |row| row.get(0))?;
        Ok(count)
    }
}

pub fn default_database_path() -> Result<PathBuf, AppError> {
    let base = dirs::data_dir().ok_or_else(|| {
        AppError::Configuration("Could not resolve the application data directory.".into())
    })?;
    Ok(base.join("CodeAtlas").join("codeatlas.db"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn migrations_create_core_tables() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("test.db");
        let db = Database::open(&db_path).expect("open db");

        assert_eq!(db.migration_version().unwrap(), 1);
        assert_eq!(db.repository_count().unwrap(), 0);

        let tables: Vec<String> = {
            let mut stmt = db
                .connection()
                .prepare(
                    "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name",
                )
                .unwrap();
            stmt.query_map([], |row| row.get(0))
                .unwrap()
                .filter_map(Result::ok)
                .collect()
        };

        assert!(tables.iter().any(|t| t == "repositories"));
        assert!(tables.iter().any(|t| t == "files"));
        assert!(tables.iter().any(|t| t == "symbols"));
        assert!(tables.iter().any(|t| t == "dependencies"));
        assert!(tables.iter().any(|t| t == "diagnostics"));
    }

    #[test]
    fn migrate_is_idempotent() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("test.db");
        let mut db = Database::open(&db_path).expect("open db");
        db.migrate().expect("second migrate");
        assert_eq!(db.migration_version().unwrap(), 1);
    }
}
