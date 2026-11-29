use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub repository_id: String,
    pub discovered_files: u32,
    pub added_files: u32,
    pub updated_files: u32,
    pub unchanged_files: u32,
    pub removed_files: u32,
    pub parsed_files: u32,
    pub duration_ms: u64,
    pub cancelled: bool,
}
