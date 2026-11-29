import { useCallback } from "react";
import {
  addRepository,
  listRepositories,
  removeRepository,
  selectRepository,
  toAppError,
} from "@/lib/tauri";
import { useRepositoriesStore } from "@/stores/repositories";

export function useRepositories() {
  const items = useRepositoriesStore((state) => state.items);
  const loading = useRepositoriesStore((state) => state.loading);
  const error = useRepositoriesStore((state) => state.error);
  const setItems = useRepositoriesStore((state) => state.setItems);
  const setLoading = useRepositoriesStore((state) => state.setLoading);
  const setError = useRepositoriesStore((state) => state.setError);
  const removeLocal = useRepositoriesStore((state) => state.removeLocal);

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
      return summary;
    } catch (err) {
      setError(toAppError(err));
      return null;
    } finally {
      setLoading(false);
    }
  }, [refresh, setError, setLoading]);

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

  return {
    items,
    loading,
    error,
    refresh,
    openRepository,
    remove,
  };
}
