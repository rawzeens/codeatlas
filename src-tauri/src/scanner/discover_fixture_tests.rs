#[cfg(test)]
mod tests {
    use crate::scanner::discover_source_files;
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures")
            .join(name)
    }

    #[test]
    fn discovers_basic_project_sources() {
        let files = discover_source_files(&fixture("basic-project")).expect("discover");
        let paths: Vec<_> = files.iter().map(|f| f.relative_path.as_str()).collect();
        assert!(paths.contains(&"src/app.ts"));
        assert!(paths.contains(&"src/index.ts"));
        assert!(paths.contains(&"src/utils.ts"));
    }

    #[test]
    fn respects_nested_gitignore_vendor() {
        let files = discover_source_files(&fixture("nested-gitignore")).expect("discover");
        let paths: Vec<_> = files.iter().map(|f| f.relative_path.as_str()).collect();
        assert!(paths.contains(&"src/keep.ts"));
        assert!(!paths.iter().any(|path| path.contains("vendor")));
    }
}
