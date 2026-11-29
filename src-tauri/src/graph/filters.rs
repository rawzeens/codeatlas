use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GraphFilters {
    pub hide_external: Option<bool>,
    pub folder_prefix: Option<String>,
    pub languages: Option<Vec<String>>,
    pub warnings_only: Option<bool>,
}
