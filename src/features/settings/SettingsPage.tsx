import { useThemeStore } from "@/stores/theme";
import { PrivacyPanel } from "@/features/settings/PrivacyPanel";
import { PageHeader } from "@/components/layout/PageHeader";
import type { ThemeMode } from "@/types/app";

const THEME_OPTIONS: { value: ThemeMode; label: string }[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

export function SettingsPage() {
  const mode = useThemeStore((state) => state.mode);
  const setMode = useThemeStore((state) => state.setMode);

  return (
    <section className="mx-auto max-w-2xl space-y-8">
      <PageHeader
        title="Settings"
        description="Appearance and privacy controls for this device."
      />

      <section className="space-y-4 rounded-md border border-border bg-surface p-5">
        <h2 className="text-sm font-semibold">Appearance</h2>
        <div className="flex flex-wrap gap-2" role="group" aria-label="Theme">
          {THEME_OPTIONS.map((option) => {
            const selected = mode === option.value;
            return (
              <button
                key={option.value}
                type="button"
                onClick={() => setMode(option.value)}
                aria-pressed={selected}
                className={
                  selected
                    ? "rounded-md bg-primary px-3 py-2 text-sm font-medium text-white transition duration-150"
                    : "rounded-md border border-border bg-elevated px-3 py-2 text-sm text-foreground transition duration-150 hover:border-primary"
                }
              >
                {option.label}
              </button>
            );
          })}
        </div>
      </section>

      <PrivacyPanel />

      <section className="space-y-2 rounded-md border border-border bg-surface p-5">
        <h2 className="text-sm font-semibold">About</h2>
        <p className="text-sm text-muted">
          CodeAtlas v0.1.0 · Milestone 2–3 in progress
        </p>
      </section>
    </section>
  );
}
