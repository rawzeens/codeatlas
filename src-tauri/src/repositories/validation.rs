use crate::errors::AppError;
use std::fs;
use std::path::{Path, PathBuf};

const SUPPORTED_EXTENSIONS: &[&str] = &["ts", "tsx", "js", "jsx", "mjs", "cjs"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRepositoryPath {
    pub canonical_root: PathBuf,
    pub name: String,
}

pub fn validate_repository_path(path: &str) -> Result<ValidatedRepositoryPath, AppError> {
    let raw = PathBuf::from(path);
    if !raw.exists() {
        return Err(AppError::InvalidRepository(
            "The selected path does not exist.".into(),
        ));
    }
    if !raw.is_dir() {
        return Err(AppError::InvalidRepository(
            "The selected path is not a directory.".into(),
        ));
    }

    let canonical_root = fs::canonicalize(&raw).map_err(|err| {
        AppError::PermissionDenied(format!("Could not read the selected directory: {err}"))
    })?;

    if !contains_supported_source(&canonical_root)? {
        return Err(AppError::InvalidRepository(
            "No supported TypeScript or JavaScript source files were found.".into(),
        ));
    }

    let name = canonical_root
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("repository")
        .to_string();

    Ok(ValidatedRepositoryPath {
        canonical_root,
        name,
    })
}

fn contains_supported_source(root: &Path) -> Result<bool, AppError> {
    let mut stack = vec![root.to_path_buf()];
    let mut visited = 0usize;

    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(err) => {
                return Err(AppError::PermissionDenied(format!(
                    "Could not read directory entries: {err}"
                )));
            }
        };

        for entry in entries {
            let entry = entry.map_err(|err| {
                AppError::PermissionDenied(format!("Could not read a directory entry: {err}"))
            })?;
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if file_name == ".git"
                || file_name == "node_modules"
                || file_name == "dist"
                || file_name == "build"
                || file_name == "target"
            {
                continue;
            }

            let file_type = entry.file_type().map_err(|err| {
                AppError::FileSystem(format!("Could not inspect file type: {err}"))
            })?;

            if file_type.is_symlink() {
                continue;
            }

            if file_type.is_dir() {
                stack.push(path);
                continue;
            }

            if file_type.is_file() {
                if let Some(ext) = path.extension().and_then(|value| value.to_str()) {
                    if SUPPORTED_EXTENSIONS
                        .iter()
                        .any(|supported| supported.eq_ignore_ascii_case(ext))
                    {
                        return Ok(true);
                    }
                }
            }

            visited += 1;
            if visited > 50_000 {
                break;
            }
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn rejects_missing_path() {
        let err = validate_repository_path("/definitely/missing/codeatlas-path").unwrap_err();
        assert!(matches!(err, AppError::InvalidRepository(_)));
    }

    #[test]
    fn accepts_directory_with_supported_source() {
        let dir = tempdir().expect("tempdir");
        File::create(dir.path().join("main.ts")).expect("create file");
        let validated = validate_repository_path(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(validated.name, dir.path().file_name().unwrap().to_string_lossy());
    }

    #[test]
    fn rejects_directory_without_supported_source() {
        let dir = tempdir().expect("tempdir");
        File::create(dir.path().join("readme.md")).expect("create file");
        let err = validate_repository_path(dir.path().to_str().unwrap()).unwrap_err();
        assert!(matches!(err, AppError::InvalidRepository(_)));
    }
}
