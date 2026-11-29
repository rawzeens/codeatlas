import { create } from "zustand";
import type { ScanProgressEvent } from "@/types/scanning";

type ScanningState = {
  activeRepositoryId: string | null;
  progress: ScanProgressEvent | null;
  cancelled: boolean;
  setProgress: (progress: ScanProgressEvent) => void;
  setActiveRepositoryId: (id: string | null) => void;
  requestCancel: () => void;
  reset: () => void;
};

export const useScanningStore = create<ScanningState>((set) => ({
  activeRepositoryId: null,
  progress: null,
  cancelled: false,
  setProgress: (progress) => set({ progress, activeRepositoryId: progress.repositoryId }),
  setActiveRepositoryId: (activeRepositoryId) => set({ activeRepositoryId }),
  requestCancel: () => set({ cancelled: true }),
  reset: () =>
    set({
      activeRepositoryId: null,
      progress: null,
      cancelled: false,
    }),
}));
