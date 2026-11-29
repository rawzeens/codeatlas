use crate::parsers::adapter::LanguageAdapter;
use crate::parsers::exports::ParsedExport;
use crate::parsers::imports::ParsedImport;
use crate::parsers::result::ParseResult;
use crate::parsers::types::ImportKind;

/// Initial TypeScript/JavaScript adapter using conservative text heuristics.
/// Tree-sitter lands in a later Milestone 4 commit series.
pub struct TypeScriptAdapter;

impl LanguageAdapter for TypeScriptAdapter {
    fn language_id(&self) -> &'static str {
        "typescript"
    }

    fn supports_extension(&self, extension: &str) -> bool {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs"
        )
    }

    fn parse(&self, _path: &str, source: &str) -> ParseResult {
        let mut result = ParseResult::default();

        for (index, line) in source.lines().enumerate() {
            let line_no = (index as u32).saturating_add(1);
            let trimmed = line.trim();

            if let Some(import) = extract_import(trimmed, line_no) {
                result.imports.push(import);
            }
            if let Some(export) = extract_export(trimmed, line_no) {
                result.exports.push(export);
            }
        }

        result
    }
}

fn extract_import(line: &str, source_line: u32) -> Option<ParsedImport> {
    let is_type_only = line.starts_with("import type ");
    if !(line.starts_with("import ") || line.contains("require(") || line.contains("import(")) {
        return None;
    }

    let kind = if line.contains("require(") {
        ImportKind::Require
    } else if line.contains("import(") {
        ImportKind::Dynamic
    } else if is_type_only {
        ImportKind::TypeOnly
    } else {
        ImportKind::Static
    };

    let raw_specifier = line
        .split('"')
        .nth(1)
        .or_else(|| line.split('\'').nth(1))
        .unwrap_or("")
        .to_string();

    Some(ParsedImport {
        raw_specifier,
        kind,
        is_type_only,
        source_line,
        imported_names: Vec::new(),
    })
}

fn extract_export(line: &str, source_line: u32) -> Option<ParsedExport> {
    if !line.starts_with("export ") {
        return None;
    }
    let is_default = line.starts_with("export default");
    let is_reexport = line.contains(" from ");
    let name = if is_default {
        "default".to_string()
    } else {
        line.split_whitespace()
            .nth(2)
            .unwrap_or("anonymous")
            .trim_matches(|c| c == '{' || c == '}' || c == ',' || c == ';')
            .to_string()
    };

    Some(ParsedExport {
        name,
        is_default,
        is_reexport,
        source_line,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_static_import_and_export() {
        let adapter = TypeScriptAdapter;
        let source = "import { createUser } from \"./users\";\nexport function UserForm() {}\n";
        let parsed = adapter.parse("UserForm.ts", source);
        assert_eq!(parsed.imports.len(), 1);
        assert_eq!(parsed.imports[0].raw_specifier, "./users");
        assert_eq!(parsed.exports.len(), 1);
    }
}
