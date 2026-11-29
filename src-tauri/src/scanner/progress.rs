use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScanStage {
    DiscoveringFiles,
    ReadingConfiguration,
    ParsingSourceFiles,
    ResolvingDependencies,
    BuildingGraph,
    RunningDiagnostics,
    SavingIndex,
}

impl ScanStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::DiscoveringFiles => "Discovering files",
            Self::ReadingConfiguration => "Reading configuration",
            Self::ParsingSourceFiles => "Parsing source files",
            Self::ResolvingDependencies => "Resolving dependencies",
            Self::BuildingGraph => "Building graph",
            Self::RunningDiagnostics => "Running diagnostics",
            Self::SavingIndex => "Saving index",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgressEvent {
    pub repository_id: String,
    pub stage: ScanStage,
    pub stage_label: String,
    pub percent: u8,
    pub processed_files: u32,
    pub total_files: u32,
    pub current_path: Option<String>,
    pub elapsed_ms: u64,
}

pub const SCAN_PROGRESS_EVENT: &str = "scan-progress";
