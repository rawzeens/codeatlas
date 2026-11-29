use crate::parsers::exports::ParsedExport;
use crate::parsers::imports::ParsedImport;
use crate::parsers::symbols::ParsedSymbol;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ParseResult {
    pub symbols: Vec<ParsedSymbol>,
    pub imports: Vec<ParsedImport>,
    pub exports: Vec<ParsedExport>,
    pub diagnostics: Vec<String>,
}
