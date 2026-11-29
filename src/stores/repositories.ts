import { create } from "zustand";
import type { AppError } from "@/types/app";
import type { RepositorySummary } from "@/types/repository";

type RepositoriesState = {
  items: RepositorySummary[];
  loading: boolean;
  error: AppError | null;
  setItems: (items: RepositorySummary[]) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: AppError | null) => void;
  removeLocal: (id: string) => void;
};

export const useRepositoriesStore = create<RepositoriesState>((set) => ({
  items: [],
  loading: false,
  error: null,
  setItems: (items) => set({ items }),
  setLoading: (loading) => set({ loading }),
  setError: (error) => set({ error }),
  removeLocal: (id) =>
    set((state) => ({ items: state.items.filter((item) => item.id !== id) })),
}));
