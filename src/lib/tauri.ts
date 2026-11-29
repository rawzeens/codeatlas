import { invoke } from "@tauri-apps/api/core";
import type { AppError, AppInfo, DatabaseStatus } from "@/types/app";
import type { RepositoryOverview } from "@/types/overview";
import type { RepositorySummary } from "@/types/repository";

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

export async function selectRepository(): Promise<string | null> {
  if (!isTauriRuntime()) {
    throw {
      code: "CONFIGURATION",
      message: "Opening repositories requires the CodeAtlas desktop app.",
      recoverable: true,
      suggestedAction: "Launch CodeAtlas with npm run tauri dev.",
    } satisfies AppError;
  }
  return invoke<string | null>("select_repository");
}

export async function listRepositories(): Promise<RepositorySummary[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invoke<RepositorySummary[]>("list_repositories");
}

export async function addRepository(path: string): Promise<RepositorySummary> {
  if (!isTauriRuntime()) {
    throw {
      code: "CONFIGURATION",
      message: "Opening repositories requires the CodeAtlas desktop app.",
      recoverable: true,
      suggestedAction: "Launch CodeAtlas with npm run tauri dev.",
    } satisfies AppError;
  }
  return invoke<RepositorySummary>("add_repository", { path });
}

export async function removeRepository(repositoryId: string): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invoke("remove_repository", { repositoryId });
}

export async function getRepositoryOverview(
  repositoryId: string,
): Promise<RepositoryOverview> {
  if (!isTauriRuntime()) {
    throw {
      code: "CONFIGURATION",
      message: "Repository overview requires the CodeAtlas desktop app.",
      recoverable: true,
    } satisfies AppError;
  }
  return invoke<RepositoryOverview>("get_repository_overview", { repositoryId });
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
