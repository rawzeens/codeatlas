use crate::errors::AppError;
use std::fs;
use std::path::Path;

pub fn hash_file_contents(path: &Path) -> Result<String, AppError> {
    let bytes = fs::read(path).map_err(|err| {
        AppError::FileSystem(format!("Could not read file for hashing: {err}"))
    })?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

pub fn count_lines(contents: &[u8]) -> u32 {
    if contents.is_empty() {
        return 0;
    }
    let mut lines = 1u32;
    for byte in contents {
        if *byte == b'\n' {
            lines = lines.saturating_add(1);
        }
    }
    if contents.last() == Some(&b'\n') {
        lines = lines.saturating_sub(1);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn counts_lines() {
        assert_eq!(count_lines(b""), 0);
        assert_eq!(count_lines(b"one"), 1);
        assert_eq!(count_lines(b"one\ntwo\n"), 2);
    }

    #[test]
    fn hashes_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.ts");
        let mut file = File::create(&path).unwrap();
        write!(file, " consoles ").unwrap();
        let hash = hash_file_contents(&path).unwrap();
        assert_eq!(hash.len(), 64);
    }
}
