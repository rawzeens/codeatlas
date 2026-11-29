use crate::errors::AppError;
use crate::scanner::exclusions::{is_excluded_dir_name, DEFAULT_MAX_FILE_BYTES};
use crate::scanner::hash::count_lines;
use crate::scanner::language::detect_language;
use chrono::{DateTime, Utc};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredFile {
    pub relative_path: String,
    pub absolute_path: PathBuf,
    pub language: String,
    pub content_hash: String,
    pub byte_size: u64,
    pub line_count: u32,
    pub modified_at: DateTime<Utc>,
}

pub fn discover_source_files(root: &Path) -> Result<Vec<DiscoveredFile>, AppError> {
    let canonical_root = fs::canonicalize(root).map_err(|err| {
        AppError::PermissionDenied(format!("Could not canonicalize repository root: {err}"))
    })?;

    let mut walker = WalkBuilder::new(&canonical_root);
    walker
        .hidden(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .follow_links(false)
        .filter_entry(|entry| {
            if entry.depth() == 0 {
                return true;
            }
            let name = entry.file_name().to_string_lossy();
            !(entry.file_type().is_some_and(|ft| ft.is_dir()) && is_excluded_dir_name(&name))
        });

    let mut files = Vec::new();

    for entry in walker.build() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                eprintln!("CodeAtlas skipped an unreadable path during discovery: {err}");
                continue;
            }
        };

        let path = entry.path();
        if !entry.file_type().is_some_and(|ft| ft.is_file()) {
            continue;
        }
        if !path.starts_with(&canonical_root) {
            continue;
        }

        let Some(language) = detect_language(path) else {
            continue;
        };

        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(err) => {
                eprintln!("CodeAtlas skipped a file due to metadata error: {err}");
                continue;
            }
        };

        if metadata.len() > DEFAULT_MAX_FILE_BYTES {
            continue;
        }

        let contents = match fs::read(path) {
            Ok(contents) => contents,
            Err(err) => {
                eprintln!("CodeAtlas could not read a source file: {err}");
                continue;
            }
        };

        if contents.iter().take(8000).any(|byte| *byte == 0) {
            continue;
        }

        let relative_path = path
            .strip_prefix(&canonical_root)
            .map_err(|_| AppError::Internal("Discovered path escaped repository root.".into()))?
            .to_string_lossy()
            .replace('\\', "/");

        files.push(DiscoveredFile {
            relative_path,
            absolute_path: path.to_path_buf(),
            language: language.as_str().to_string(),
            content_hash: blake3::hash(&contents).to_hex().to_string(),
            byte_size: metadata.len(),
            line_count: count_lines(&contents),
            modified_at: system_time_to_utc(metadata.modified().ok()),
        });
    }

    files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    Ok(files)
}

fn system_time_to_utc(value: Option<SystemTime>) -> DateTime<Utc> {
    value
        .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
        .and_then(|duration| {
            DateTime::<Utc>::from_timestamp(duration.as_secs() as i64, duration.subsec_nanos())
        })
        .unwrap_or_else(Utc::now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn discovers_supported_files_and_skips_node_modules() {
        let dir = tempdir().unwrap();
        create_dir_all(dir.path().join("src")).unwrap();
        create_dir_all(dir.path().join("node_modules/pkg")).unwrap();
        File::create(dir.path().join("src/app.ts"))
            .and_then(|mut f| write!(f, "export const x = 1;\n"))
            .unwrap();
        File::create(dir.path().join("node_modules/pkg/index.js"))
            .and_then(|mut f| write!(f, "module.exports = 1;\n"))
            .unwrap();

        let files = discover_source_files(dir.path()).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].relative_path, "src/app.ts");
    }
}
