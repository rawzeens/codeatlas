export type Severity = "info" | "warning" | "error";

export type DiagnosticItem = {
  id: string;
  repositoryId: string;
  fileId?: string | null;
  ruleId: string;
  severity: Severity;
  title: string;
  message: string;
  evidence?: string | null;
  startLine?: number | null;
};
