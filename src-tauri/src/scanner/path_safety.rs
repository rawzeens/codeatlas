use crate::errors::AppError;
use std::path::{Path, PathBuf};

pub fn ensure_inside_root(root: &Path, candidate: &Path) -> Result<PathBuf, AppError> {
    let canonical_root = root.canonicalize().map_err(|err| {
        AppError::PermissionDenied(format!("Could not canonicalize root: {err}"))
    })?;
    let canonical_candidate = candidate.canonicalize().map_err(|err| {
        AppError::PermissionDenied(format!("Could not canonicalize path: {err}"))
    })?;

    if !canonical_candidate.starts_with(&canonical_root) {
        return Err(AppError::PermissionDenied(
            "Path escaped the selected repository root.".into(),
        ));
    }

    Ok(canonical_candidate)
}
