import { useEffect, useState } from "react";
import { getAppInfo, getDatabaseStatus, toAppError } from "@/lib/tauri";
import type { AppError, AppInfo, DatabaseStatus } from "@/types/app";

export function WelcomePage() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [db, setDb] = useState<DatabaseStatus | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const [appInfo, databaseStatus] = await Promise.all([
          getAppInfo(),
          getDatabaseStatus(),
        ]);
        if (!cancelled) {
          setInfo(appInfo);
          setDb(databaseStatus);
        }
      } catch (err) {
        if (!cancelled) {
          setError(toAppError(err));
        }
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <section className="space-y-8">
      <div className="space-y-3">
        <p className="text-sm font-medium uppercase tracking-[0.14em] text-muted">
          Local-first architecture explorer
        </p>
        <h1 className="max-w-2xl text-4xl font-semibold tracking-tight text-foreground">
          Understand any codebase visually.
        </h1>
        <p className="max-w-xl text-base leading-relaxed text-muted">
          CodeAtlas scans a local TypeScript or JavaScript repository and builds
          an interactive map of files, symbols, and dependencies — entirely
          offline.
        </p>
      </div>

      <div className="flex flex-wrap gap-3">
        <button
          type="button"
          disabled
          className="rounded-md bg-primary px-4 py-2.5 text-sm font-medium text-white opacity-60"
          title="Repository selection arrives in Milestone 2"
        >
          Open Repository
        </button>
        <p className="self-center text-sm text-muted">
          Folder picker ships in Milestone 2.
        </p>
      </div>

      {error ? (
        <div
          role="alert"
          className="rounded-md border border-danger/40 bg-danger/10 px-4 py-3 text-sm"
        >
          <p className="font-medium text-danger">{error.message}</p>
          {error.suggestedAction ? (
            <p className="mt-1 text-muted">{error.suggestedAction}</p>
          ) : null}
        </div>
      ) : null}

      <div className="grid gap-4 sm:grid-cols-3">
        <StatusCard
          label="Application"
          value={info ? `${info.name} v${info.version}` : "Loading…"}
        />
        <StatusCard
          label="Database migration"
          value={db ? `v${db.migrationVersion}` : "Loading…"}
        />
        <StatusCard
          label="Indexed repositories"
          value={db ? String(db.repositoryCount) : "Loading…"}
        />
      </div>

      <div className="rounded-md border border-border bg-surface p-5">
        <h2 className="text-sm font-semibold text-foreground">Recent repositories</h2>
        <p className="mt-2 text-sm text-muted">
          No repositories yet. After Milestone 2 you will open a local folder and
          it will appear here.
        </p>
      </div>
    </section>
  );
}

function StatusCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-md border border-border bg-surface p-4">
      <p className="text-xs uppercase tracking-wide text-muted">{label}</p>
      <p className="mt-2 font-mono text-sm text-foreground">{value}</p>
    </div>
  );
}
