use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceLanguage {
    TypeScript,
    TypeScriptReact,
    JavaScript,
    JavaScriptReact,
    ModuleJavaScript,
    CommonJs,
}

impl SourceLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TypeScript => "typescript",
            Self::TypeScriptReact => "tsx",
            Self::JavaScript => "javascript",
            Self::JavaScriptReact => "jsx",
            Self::ModuleJavaScript => "mjs",
            Self::CommonJs => "cjs",
        }
    }
}

pub fn detect_language(path: &Path) -> Option<SourceLanguage> {
    let ext = path.extension()?.to_str()?;
    match ext.to_ascii_lowercase().as_str() {
        "ts" => Some(SourceLanguage::TypeScript),
        "tsx" => Some(SourceLanguage::TypeScriptReact),
        "js" => Some(SourceLanguage::JavaScript),
        "jsx" => Some(SourceLanguage::JavaScriptReact),
        "mjs" => Some(SourceLanguage::ModuleJavaScript),
        "cjs" => Some(SourceLanguage::CommonJs),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn detects_supported_extensions() {
        assert_eq!(
            detect_language(&PathBuf::from("app.tsx")),
            Some(SourceLanguage::TypeScriptReact)
        );
        assert_eq!(detect_language(&PathBuf::from("readme.md")), None);
    }
}
