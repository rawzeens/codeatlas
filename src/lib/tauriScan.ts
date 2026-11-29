import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "@/lib/tauri";
import type { AppError } from "@/types/app";

export type ScanSummary = {
  repositoryId: string;
  discoveredFiles: number;
  addedFiles: number;
  updatedFiles: number;
  unchangedFiles: number;
  removedFiles: number;
  parsedFiles: number;
  durationMs: number;
  cancelled: boolean;
};

export type ScanOptions = {
  maxFileBytes?: number;
  includeHidden?: boolean;
};

export async function scanRepository(
  repositoryId: string,
  options?: ScanOptions,
): Promise<ScanSummary> {
  if (!isTauriRuntime()) {
    throw {
      code: "CONFIGURATION",
      message: "Scanning requires the CodeAtlas desktop app.",
      recoverable: true,
    } satisfies AppError;
  }
  return invoke<ScanSummary>("scan_repository", { repositoryId, options });
}

export async function cancelScan(repositoryId: string): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("cancel_scan", { repositoryId });
}
