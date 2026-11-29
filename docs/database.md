# CodeAtlas Database Design

## Principles

- SQLite stores the local index only
- Schema changes use migrations (never ad-hoc `CREATE TABLE` at runtime)
- Cascade deletes keep indexes consistent when repositories or files are removed
- Keep database access behind a repository layer in Rust

## Tables

### repositories

```sql
CREATE TABLE repositories (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    last_scanned_at TEXT,
    last_scan_duration_ms INTEGER,
    schema_version INTEGER NOT NULL DEFAULT 1
);
```

### files

```sql
CREATE TABLE files (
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

CREATE INDEX idx_files_repository
ON files(repository_id);
```

### symbols

```sql
CREATE TABLE symbols (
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

CREATE INDEX idx_symbols_file
ON symbols(file_id);

CREATE INDEX idx_symbols_name
ON symbols(name);
```

### dependencies

```sql
CREATE TABLE dependencies (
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

CREATE INDEX idx_dependencies_source
ON dependencies(source_file_id);

CREATE INDEX idx_dependencies_target
ON dependencies(target_file_id);
```

### diagnostics

```sql
CREATE TABLE diagnostics (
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
```

## Search indexing

Symbol and file search should use SQLite FTS5 (or an equivalently indexed approach) so results remain responsive on large repositories. Exact FTS schema is introduced in the Search milestone.

## Migration policy

- Every schema change lands as a numbered migration under `src-tauri/migrations/`
- Application startup applies pending migrations only
- Do not regenerate tables manually during normal startup
- Bump `schema_version` when a migration meaningfully changes repository records

## Storage location

Index data lives in the application data directory provided by Tauri (platform-specific). Absolute repository paths are stored to reopen projects; source file contents are not stored wholesale—only metadata, hashes, extracted symbols, dependencies, and diagnostics.

Users can delete a repository index from the UI, which removes related rows via cascades.
