-- CodeAtlas initial schema (Milestone 1 foundation)
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS repositories (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    last_scanned_at TEXT,
    last_scan_duration_ms INTEGER,
    schema_version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS files (
    id TEXT PRIMARY KEY,
    repository_id TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    language TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    byte_size INTEGER NOT NULL,
    line_count INTEGER NOT NULL,
    modified_at TEXT NOT NULL,
    parse_status TEXT NOT NULL,
    parse_error TEXT,
    FOREIGN KEY (repository_id) REFERENCES repositories(id)
        ON DELETE CASCADE,
    UNIQUE(repository_id, relative_path)
);

CREATE INDEX IF NOT EXISTS idx_files_repository
ON files(repository_id);

CREATE TABLE IF NOT EXISTS symbols (
    id TEXT PRIMARY KEY,
    file_id TEXT NOT NULL,
    name TEXT NOT NULL,
    qualified_name TEXT,
    kind TEXT NOT NULL,
    is_exported INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    start_column INTEGER NOT NULL,
    end_line INTEGER NOT NULL,
    end_column INTEGER NOT NULL,
    FOREIGN KEY (file_id) REFERENCES files(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_symbols_file
ON symbols(file_id);

CREATE INDEX IF NOT EXISTS idx_symbols_name
ON symbols(name);

CREATE TABLE IF NOT EXISTS dependencies (
    id TEXT PRIMARY KEY,
    source_file_id TEXT NOT NULL,
    target_file_id TEXT,
    raw_specifier TEXT NOT NULL,
    dependency_kind TEXT NOT NULL,
    resolution_status TEXT NOT NULL,
    source_line INTEGER,
    FOREIGN KEY (source_file_id) REFERENCES files(id)
        ON DELETE CASCADE,
    FOREIGN KEY (target_file_id) REFERENCES files(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_dependencies_source
ON dependencies(source_file_id);

CREATE INDEX IF NOT EXISTS idx_dependencies_target
ON dependencies(target_file_id);

CREATE TABLE IF NOT EXISTS diagnostics (
    id TEXT PRIMARY KEY,
    repository_id TEXT NOT NULL,
    file_id TEXT,
    rule_id TEXT NOT NULL,
    severity TEXT NOT NULL,
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    evidence TEXT,
    start_line INTEGER,
    created_at TEXT NOT NULL,
    FOREIGN KEY (repository_id) REFERENCES repositories(id)
        ON DELETE CASCADE,
    FOREIGN KEY (file_id) REFERENCES files(id)
        ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_diagnostics_repository
ON diagnostics(repository_id);
