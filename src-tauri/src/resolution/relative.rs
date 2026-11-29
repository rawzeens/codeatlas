use std::path::{Path, PathBuf};

pub fn join_relative(from_file: &Path, specifier: &str) -> PathBuf {
    let parent = from_file.parent().unwrap_or_else(|| Path::new("."));
    parent.join(specifier)
}
