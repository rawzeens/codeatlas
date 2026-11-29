import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime, toAppError } from "@/lib/tauri";
import type { AppError } from "@/types/app";
import type { GraphData } from "@/types/graph";

export { toAppError };

export async function getDependencyGraph(
  repositoryId: string,
): Promise<GraphData> {
  if (!isTauriRuntime()) {
    throw {
      code: "CONFIGURATION",
      message: "The dependency graph requires the CodeAtlas desktop app.",
      recoverable: true,
    } satisfies AppError;
  }
  return invoke<GraphData>("get_dependency_graph", { repositoryId });
}
