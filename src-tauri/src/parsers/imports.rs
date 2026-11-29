use crate::parsers::types::ImportKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedImport {
    pub raw_specifier: String,
    pub kind: ImportKind,
    pub is_type_only: bool,
    pub source_line: u32,
    pub imported_names: Vec<String>,
}
