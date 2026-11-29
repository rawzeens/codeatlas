use crate::diagnostics::severity::Severity;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticRecord {
    pub id: String,
    pub repository_id: String,
    pub file_id: Option<String>,
    pub rule_id: String,
    pub severity: Severity,
    pub title: String,
    pub message: String,
    pub evidence: Option<String>,
    pub start_line: Option<u32>,
}
