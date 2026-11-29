export type ScanStage =
  | "discoveringFiles"
  | "readingConfiguration"
  | "parsingSourceFiles"
  | "resolvingDependencies"
  | "buildingGraph"
  | "runningDiagnostics"
  | "savingIndex";

export type ScanProgressEvent = {
  repositoryId: string;
  stage: ScanStage;
  stageLabel: string;
  percent: number;
  processedFiles: number;
  totalFiles: number;
  currentPath?: string | null;
  elapsedMs: number;
};
