use crate::errors::AppError;
use crate::parsers::{LanguageAdapter, TypeScriptAdapter};
use crate::parsers::types::ImportKind;
use rusqlite::{params, Connection};
use std::fs;
use std::path::Path;
use uuid::Uuid;

pub fn parse_pending_files(
    conn: &Connection,
    root: &Path,
    file_ids: &[String],
) -> Result<u32, AppError> {
    let adapter = TypeScriptAdapter;
    let mut parsed = 0u32;

    for file_id in file_ids {
        let (relative_path, language): (String, String) = conn.query_row(
            "SELECT relative_path, language FROM files WHERE id = ?1",
            params![file_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        let extension = Path::new(&relative_path)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        if !adapter.supports_extension(extension) {
            continue;
        }

        let absolute = root.join(&relative_path);
        let source = match fs::read_to_string(&absolute) {
            Ok(source) => source,
            Err(err) => {
                conn.execute(
                    "UPDATE files SET parse_status = 'failed', parse_error = ?1 WHERE id = ?2",
                    params![err.to_string(), file_id],
                )?;
                continue;
            }
        };

        let result = adapter.parse(&relative_path, &source);
        if !result.diagnostics.is_empty() {
            conn.execute(
                "UPDATE files SET parse_status = 'failed', parse_error = ?1 WHERE id = ?2",
                params![result.diagnostics.join("; "), file_id],
            )?;
        } else {
            conn.execute(
                "UPDATE files SET parse_status = 'ok', parse_error = NULL WHERE id = ?1",
                params![file_id],
            )?;
        }

        conn.execute("DELETE FROM symbols WHERE file_id = ?1", params![file_id])?;
        conn.execute(
            "DELETE FROM dependencies WHERE source_file_id = ?1",
            params![file_id],
        )?;

        for symbol in result.symbols {
            conn.execute(
                "INSERT INTO symbols (
                    id, file_id, name, kind, is_exported,
                    start_line, start_column, end_line, end_column
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    Uuid::new_v4().to_string(),
                    file_id,
                    symbol.name,
                    format!("{:?}", symbol.kind).to_lowercase(),
                    if symbol.is_exported { 1 } else { 0 },
                    symbol.start_line,
                    symbol.start_column,
                    symbol.end_line,
                    symbol.end_column,
                ],
            )?;
        }

        for import in result.imports {
            let kind = match import.kind {
                ImportKind::Static => "StaticImport",
                ImportKind::Dynamic => "DynamicImport",
                ImportKind::TypeOnly => "TypeOnlyImport",
                ImportKind::Require => "Require",
                ImportKind::ReExport => "ReExport",
            };
            conn.execute(
                "INSERT INTO dependencies (
                    id, source_file_id, raw_specifier, dependency_kind,
                    resolution_status, source_line
                 ) VALUES (?1, ?2, ?3, ?4, 'unresolved', ?5)",
                params![
                    Uuid::new_v4().to_string(),
                    file_id,
                    import.raw_specifier,
                    kind,
                    import.source_line,
                ],
            )?;
        }

        let _ = language;
        parsed += 1;
    }

    Ok(parsed)
}
