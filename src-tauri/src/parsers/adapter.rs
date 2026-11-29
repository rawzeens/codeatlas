//! Common language-adapter interface for future multi-language support.

/// Placeholder trait for Milestone 4. Implementations will extract imports,
/// exports, and symbols from source text without executing code.
pub trait LanguageAdapter {
    fn language_id(&self) -> &'static str;
}
