import { create } from "zustand";
import type { ThemeMode } from "@/types/app";

type ThemeState = {
  mode: ThemeMode;
  resolved: "light" | "dark";
  setMode: (mode: ThemeMode) => void;
  hydrate: () => void;
};

const STORAGE_KEY = "codeatlas.theme";

function resolveMode(mode: ThemeMode): "light" | "dark" {
  if (mode === "system") {
    return window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
  }
  return mode;
}

function applyTheme(resolved: "light" | "dark") {
  const root = document.documentElement;
  root.classList.toggle("dark", resolved === "dark");
  root.style.colorScheme = resolved;
}

export const useThemeStore = create<ThemeState>((set, get) => ({
  mode: "system",
  resolved: "dark",
  setMode: (mode) => {
    localStorage.setItem(STORAGE_KEY, mode);
    const resolved = resolveMode(mode);
    applyTheme(resolved);
    set({ mode, resolved });
  },
  hydrate: () => {
    const stored = localStorage.getItem(STORAGE_KEY) as ThemeMode | null;
    const mode: ThemeMode =
      stored === "light" || stored === "dark" || stored === "system"
        ? stored
        : "system";
    const resolved = resolveMode(mode);
    applyTheme(resolved);
    set({ mode, resolved });
  },
}));

export function subscribeSystemTheme() {
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  const listener = () => {
    const { mode } = useThemeStore.getState();
    if (mode === "system") {
      useThemeStore.getState().setMode("system");
    }
  };
  media.addEventListener("change", listener);
  return () => media.removeEventListener("change", listener);
}
