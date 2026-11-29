use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOptions {
    pub max_file_bytes: Option<u64>,
    pub include_hidden: Option<bool>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            max_file_bytes: None,
            include_hidden: Some(false),
        }
    }
}
