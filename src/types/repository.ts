export type RepositorySummary = {
  id: string;
  name: string;
  rootPath: string;
  createdAt: string;
  lastScannedAt: string | null;
  fileCount: number;
  warningCount: number;
};
