import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ScanProgressEvent } from "@/types/scanning";
import { isTauriRuntime } from "@/lib/tauri";

export const SCAN_PROGRESS_EVENT = "scan-progress";

export async function listenScanProgress(
  onEvent: (event: ScanProgressEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => undefined;
  }
  return listen<ScanProgressEvent>(SCAN_PROGRESS_EVENT, (event) => {
    onEvent(event.payload);
  });
}
