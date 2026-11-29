use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub repository_id: String,
    pub discovered_files: u32,
    pub duration_ms: u64,
    pub cancelled: bool,
}
