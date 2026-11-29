use crate::scanner::progress::ScanStage;

pub fn stage_order() -> [ScanStage; 7] {
    [
        ScanStage::DiscoveringFiles,
        ScanStage::ReadingConfiguration,
        ScanStage::ParsingSourceFiles,
        ScanStage::ResolvingDependencies,
        ScanStage::BuildingGraph,
        ScanStage::RunningDiagnostics,
        ScanStage::SavingIndex,
    ]
}
