import { useCallback } from "react";
import {
  addRepository,
  listRepositories,
  removeRepository,
  selectRepository,
  toAppError,
} from "@/lib/tauri";
import { cancelScan, scanRepository } from "@/lib/tauriScan";
import { useRepositoriesStore } from "@/stores/repositories";
import { useScanningStore } from "@/stores/scanning";
import { useScanProgress } from "@/hooks/useScanProgress";

export function useRepositoryWorkflow() {
  const items = useRepositoriesStore((state) => state.items);
  const loading = useRepositoriesStore((state) => state.loading);
  const error = useRepositoriesStore((state) => state.error);
  const setItems = useRepositoriesStore((state) => state.setItems);
  const setLoading = useRepositoriesStore((state) => state.setLoading);
  const setError = useRepositoriesStore((state) => state.setError);
  const removeLocal = useRepositoriesStore((state) => state.removeLocal);

  const activeRepositoryId = useScanningStore((state) => state.activeRepositoryId);
  const setActiveRepositoryId = useScanningStore((state) => state.setActiveRepositoryId);
  const resetScan = useScanningStore((state) => state.reset);
  const { progress } = useScanProgress();

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const repositories = await listRepositories();
      setItems(repositories);
    } catch (err) {
      setError(toAppError(err));
    } finally {
      setLoading(false);
    }
  }, [setError, setItems, setLoading]);

  const runScan = useCallback(
    async (repositoryId: string) => {
      setActiveRepositoryId(repositoryId);
      setError(null);
      try {
        const summary = await scanRepository(repositoryId);
        await refresh();
        if (summary.cancelled) {
          setError({
            code: "SCAN_CANCELLED",
            message: "Scan cancelled. The previous valid index was kept.",
            recoverable: true,
          });
        }
        return summary;
      } catch (err) {
        setError(toAppError(err));
        return null;
      } finally {
        resetScan();
      }
    },
    [refresh, resetScan, setActiveRepositoryId, setError],
  );

  const openRepository = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const selected = await selectRepository();
      if (!selected) {
        return null;
      }
      const summary = await addRepository(selected);
      await refresh();
      await runScan(summary.id);
      return summary;
    } catch (err) {
      setError(toAppError(err));
      return null;
    } finally {
      setLoading(false);
    }
  }, [refresh, runScan, setError, setLoading]);

  const remove = useCallback(
    async (id: string) => {
      setError(null);
      try {
        await removeRepository(id);
        removeLocal(id);
      } catch (err) {
        setError(toAppError(err));
      }
    },
    [removeLocal, setError],
  );

  const cancelActiveScan = useCallback(async () => {
    if (!activeRepositoryId) {
      return;
    }
    await cancelScan(activeRepositoryId);
  }, [activeRepositoryId]);

  return {
    items,
    loading,
    error,
    progress,
    scanning: Boolean(activeRepositoryId),
    refresh,
    openRepository,
    rescan: runScan,
    remove,
    cancelActiveScan,
  };
}
