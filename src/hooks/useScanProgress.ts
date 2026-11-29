import { useEffect } from "react";
import { listenScanProgress } from "@/lib/scanEvents";
import { useScanningStore } from "@/stores/scanning";

export function useScanProgress() {
  const setProgress = useScanningStore((state) => state.setProgress);
  const progress = useScanningStore((state) => state.progress);
  const reset = useScanningStore((state) => state.reset);
  const requestCancel = useScanningStore((state) => state.requestCancel);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;

    void listenScanProgress((event) => {
      if (!disposed) {
        setProgress(event);
      }
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [setProgress]);

  return { progress, reset, requestCancel };
}
