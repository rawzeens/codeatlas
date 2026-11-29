use crate::errors::AppError;
use crate::resolution::{join_relative, with_extensions, ResolutionStatus};
use rusqlite::{params, Connection};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn resolve_repository_imports(
    conn: &Connection,
    repository_id: &str,
) -> Result<u32, AppError> {
    let mut file_stmt =
        conn.prepare("SELECT id, relative_path FROM files WHERE repository_id = ?1")?;
    let files = file_stmt
        .query_map(params![repository_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let by_path: HashMap<String, String> = files
        .iter()
        .map(|(id, path)| (path.clone(), id.clone()))
        .collect();

    let mut dep_stmt = conn.prepare(
        "SELECT d.id, d.source_file_id, d.raw_specifier
         FROM dependencies d
         INNER JOIN files f ON f.id = d.source_file_id
         WHERE f.repository_id = ?1",
    )?;
    let deps = dep_stmt
        .query_map(params![repository_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let path_by_id: HashMap<String, String> = files.into_iter().map(|(id, path)| (id, path)).collect();
    let mut resolved = 0u32;

    for (dep_id, source_id, specifier) in deps {
        let Some(source_path) = path_by_id.get(&source_id) else {
            continue;
        };
        let (status, target_id) = classify(&specifier, source_path, &by_path);
        conn.execute(
            "UPDATE dependencies
             SET target_file_id = ?1, resolution_status = ?2
             WHERE id = ?3",
            params![target_id, status_str(status), dep_id],
        )?;
        if status == ResolutionStatus::Resolved {
            resolved += 1;
        }
    }

    Ok(resolved)
}

fn classify(
    specifier: &str,
    source_path: &str,
    by_path: &HashMap<String, String>,
) -> (ResolutionStatus, Option<String>) {
    if specifier.starts_with('.') {
        let joined = join_relative(Path::new(source_path), specifier);
        let normalized = normalize_path(&joined);
        for candidate in with_extensions(&normalized) {
            if let Some(id) = by_path.get(&candidate) {
                return (ResolutionStatus::Resolved, Some(id.clone()));
            }
        }
        return (ResolutionStatus::Unresolved, None);
    }

    if specifier.starts_with('@') || specifier.contains('/') && !specifier.starts_with('.') {
        // Package or alias. Aliases are unresolved until tsconfig paths are applied.
        if specifier.starts_with("@/") {
            let rest = specifier.trim_start_matches("@/");
            for candidate in with_extensions(&format!("src/{rest}")) {
                if let Some(id) = by_path.get(&candidate) {
                    return (ResolutionStatus::Resolved, Some(id.clone()));
                }
            }
            return (ResolutionStatus::Unresolved, None);
        }
        return (ResolutionStatus::External, None);
    }

    if specifier.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return (ResolutionStatus::External, None);
    }

    (ResolutionStatus::Unresolved, None)
}

fn status_str(status: ResolutionStatus) -> &'static str {
    match status {
        ResolutionStatus::Resolved => "resolved",
        ResolutionStatus::External => "external",
        ResolutionStatus::Unresolved => "unresolved",
    }
}

fn normalize_path(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                parts.pop();
            }
            std::path::Component::CurDir => {}
            std::path::Component::Normal(value) => {
                parts.push(value.to_string_lossy().to_string());
            }
            _ => {}
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_specifier() {
        let mut files = HashMap::new();
        files.insert("src/users.ts".into(), "f2".into());
        let (status, id) = classify("./users", "src/app.ts", &files);
        assert_eq!(status, ResolutionStatus::Resolved);
        assert_eq!(id.as_deref(), Some("f2"));
    }

    #[test]
    fn classifies_package_as_external() {
        let files = HashMap::new();
        let (status, id) = classify("react", "src/app.ts", &files);
        assert_eq!(status, ResolutionStatus::External);
        assert!(id.is_none());
    }
}
