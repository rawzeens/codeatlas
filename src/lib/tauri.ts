import { invoke } from "@tauri-apps/api/core";
import type { AppError, AppInfo, DatabaseStatus } from "@/types/app";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function getAppInfo(): Promise<AppInfo> {
  if (!isTauriRuntime()) {
    return {
      name: "CodeAtlas",
      version: "0.1.0",
      offline: true,
    };
  }
  return invoke<AppInfo>("get_app_info");
}

export async function getDatabaseStatus(): Promise<DatabaseStatus> {
  if (!isTauriRuntime()) {
    return {
      path: "(browser preview)",
      migrationVersion: 1,
      repositoryCount: 0,
    };
  }
  return invoke<DatabaseStatus>("get_database_status");
}

export function toAppError(error: unknown): AppError {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    "message" in error
  ) {
    const value = error as AppError;
    return {
      code: value.code,
      message: value.message,
      recoverable: value.recoverable,
      suggestedAction: value.suggestedAction,
    };
  }

  return {
    code: "INTERNAL",
    message: error instanceof Error ? error.message : "An unexpected error occurred.",
    recoverable: false,
  };
}
