use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedExport {
    pub name: String,
    pub is_default: bool,
    pub is_reexport: bool,
    pub source_line: u32,
}
