use crate::parsers::adapter::LanguageAdapter;
use crate::parsers::exports::ParsedExport;
use crate::parsers::imports::ParsedImport;
use crate::parsers::result::ParseResult;
use crate::parsers::symbols::ParsedSymbol;
use crate::parsers::types::{ImportKind, SymbolKind};

/// Conservative TypeScript/JavaScript adapter. Tree-sitter can replace this
/// implementation without changing the adapter trait.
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
            if trimmed.is_empty() || trimmed.starts_with("//") {
                continue;
            }

            if let Some(import) = extract_import(trimmed, line_no) {
                result.imports.push(import);
            }
            if let Some(export) = extract_export(trimmed, line_no) {
                result.exports.push(export.clone());
                result.symbols.push(ParsedSymbol {
                    name: export.name.clone(),
                    kind: infer_symbol_kind(trimmed),
                    is_exported: true,
                    start_line: line_no,
                    start_column: 1,
                    end_line: line_no,
                    end_column: trimmed.len() as u32,
                });
            } else if let Some(symbol) = extract_local_symbol(trimmed, line_no) {
                result.symbols.push(symbol);
            }
        }

        result
    }
}

fn extract_import(line: &str, source_line: u32) -> Option<ParsedImport> {
    let is_type_only = line.starts_with("import type ");
    let is_reexport = line.starts_with("export ") && line.contains(" from ");
    let is_require = line.contains("require(");
    let is_dynamic = line.contains("import(") && !line.starts_with("import ");

    if !(line.starts_with("import ") || is_require || is_dynamic || is_reexport) {
        return None;
    }

    let kind = if is_require {
        ImportKind::Require
    } else if is_dynamic {
        ImportKind::Dynamic
    } else if is_reexport {
        ImportKind::ReExport
    } else if is_type_only {
        ImportKind::TypeOnly
    } else {
        ImportKind::Static
    };

    let raw_specifier = extract_specifier(line)?;
    let imported_names = extract_imported_names(line);

    Some(ParsedImport {
        raw_specifier,
        kind,
        is_type_only,
        source_line,
        imported_names,
    })
}

fn extract_specifier(line: &str) -> Option<String> {
    for quote in ['"', '\''] {
        if let Some(start) = line.find(quote) {
            let rest = &line[start + 1..];
            if let Some(end) = rest.find(quote) {
                return Some(rest[..end].to_string());
            }
        }
    }
    None
}

fn extract_imported_names(line: &str) -> Vec<String> {
    if let Some(start) = line.find('{') {
        if let Some(end) = line.find('}') {
            return line[start + 1..end]
                .split(',')
                .map(|part| {
                    part.split(" as ")
                        .next()
                        .unwrap_or(part)
                        .trim()
                        .to_string()
                })
                .filter(|name| !name.is_empty())
                .collect();
        }
    }
    Vec::new()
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
        named_export_identifier(line).unwrap_or_else(|| "anonymous".to_string())
    };

    Some(ParsedExport {
        name,
        is_default,
        is_reexport,
        source_line,
    })
}

fn named_export_identifier(line: &str) -> Option<String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let skip = ["export", "async", "declare", "default"];
    tokens
        .into_iter()
        .filter(|token| !skip.contains(token) && !matches!(*token, "function" | "class" | "interface" | "type" | "enum" | "const" | "let" | "var"))
        .map(|token| {
            token
                .trim_matches(|c| {
                    c == '{' || c == '}' || c == ',' || c == ';' || c == '=' || c == '(' || c == ')'
                })
                .to_string()
        })
        .find(|token| !token.is_empty())
}

fn infer_symbol_kind(line: &str) -> SymbolKind {
    if line.contains("function ") || line.contains("function(") {
        SymbolKind::Function
    } else if line.contains("class ") {
        SymbolKind::Class
    } else if line.contains("interface ") {
        SymbolKind::Interface
    } else if line.contains("type ") {
        SymbolKind::TypeAlias
    } else if line.contains("enum ") {
        SymbolKind::Enum
    } else {
        SymbolKind::Variable
    }
}

fn extract_local_symbol(line: &str, source_line: u32) -> Option<ParsedSymbol> {
    let kind = if line.starts_with("function ") {
        SymbolKind::Function
    } else if line.starts_with("class ") {
        SymbolKind::Class
    } else if line.starts_with("interface ") {
        SymbolKind::Interface
    } else {
        return None;
    };
    let name = line
        .split_whitespace()
        .nth(1)?
        .trim_matches(|c| c == '{' || c == '(' || c == ';')
        .to_string();
    Some(ParsedSymbol {
        name,
        kind,
        is_exported: false,
        start_line: source_line,
        start_column: 1,
        end_line: source_line,
        end_column: line.len() as u32,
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
        assert_eq!(parsed.imports[0].imported_names, vec!["createUser"]);
        assert_eq!(parsed.exports.len(), 1);
        assert_eq!(parsed.exports[0].name, "UserForm");
        assert_eq!(parsed.symbols.len(), 1);
    }

    #[test]
    fn extracts_type_only_and_dynamic_imports() {
        let adapter = TypeScriptAdapter;
        let source = "import type { User } from \"./types\";\nconst mod = await import(\"./lazy\");\n";
        let parsed = adapter.parse("mod.ts", source);
        assert_eq!(parsed.imports.len(), 2);
        assert_eq!(parsed.imports[0].kind, ImportKind::TypeOnly);
        assert_eq!(parsed.imports[1].kind, ImportKind::Dynamic);
    }
}
