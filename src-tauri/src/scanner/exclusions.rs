//! Built-in directory exclusions for repository scanning.

pub const DEFAULT_EXCLUDED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "dist",
    "build",
    "coverage",
    ".next",
    ".nuxt",
    ".svelte-kit",
    "out",
    "target",
    "vendor",
    ".cache",
    ".turbo",
    "storybook-static",
];

pub const DEFAULT_MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

pub fn is_excluded_dir_name(name: &str) -> bool {
    DEFAULT_EXCLUDED_DIRS
        .iter()
        .any(|excluded| excluded.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_node_modules() {
        assert!(is_excluded_dir_name("node_modules"));
        assert!(is_excluded_dir_name(".git"));
        assert!(!is_excluded_dir_name("src"));
    }
}
