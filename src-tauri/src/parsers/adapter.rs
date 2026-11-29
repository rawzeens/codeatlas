use crate::parsers::result::ParseResult;

/// Language adapters extract structure from source text without executing it.
pub trait LanguageAdapter: Send + Sync {
    fn language_id(&self) -> &'static str;
    fn supports_extension(&self, extension: &str) -> bool;
    fn parse(&self, path: &str, source: &str) -> ParseResult;
}
