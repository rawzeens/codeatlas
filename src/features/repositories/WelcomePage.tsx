import { useEffect, useState } from "react";
import { EmptyState } from "@/components/ui/EmptyState";
import { Button } from "@/components/ui/Button";
import { StatCard } from "@/components/ui/StatCard";
import { RepositoryCard } from "@/components/repository/RepositoryCard";
import {
  getAppInfo,
  getDatabaseStatus,
  listRepositories,
  removeRepository,
  toAppError,
} from "@/lib/tauri";
import { useRepositoriesStore } from "@/stores/repositories";
import type { AppError, AppInfo, DatabaseStatus } from "@/types/app";

export function WelcomePage() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [db, setDb] = useState<DatabaseStatus | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const items = useRepositoriesStore((state) => state.items);
  const setItems = useRepositoriesStore((state) => state.setItems);
  const removeLocal = useRepositoriesStore((state) => state.removeLocal);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const [appInfo, databaseStatus, repositories] = await Promise.all([
          getAppInfo(),
          getDatabaseStatus(),
          listRepositories(),
        ]);
        if (!cancelled) {
          setInfo(appInfo);
          setDb(databaseStatus);
          setItems(repositories);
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
  }, [setItems]);

  async function handleRemove(id: string) {
    try {
      await removeRepository(id);
      removeLocal(id);
    } catch (err) {
      setError(toAppError(err));
    }
  }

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
        <Button disabled title="Native folder picker wiring continues in Milestone 2">
          Open Repository
        </Button>
        <p className="self-center text-sm text-muted">
          Add a validated local folder path via the desktop commands.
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
        <StatCard
          label="Application"
          value={info ? `${info.name} v${info.version}` : "Loading…"}
        />
        <StatCard
          label="Database migration"
          value={db ? `v${db.migrationVersion}` : "Loading…"}
        />
        <StatCard
          label="Indexed repositories"
          value={db ? String(db.repositoryCount) : "Loading…"}
        />
      </div>

      {items.length === 0 ? (
        <EmptyState
          title="Recent repositories"
          description="No repositories yet. Validated local folders will appear here after you add them."
        />
      ) : (
        <div className="space-y-3">
          <h2 className="text-sm font-semibold text-foreground">Recent repositories</h2>
          {items.map((repository) => (
            <RepositoryCard
              key={repository.id}
              repository={repository}
              onOpen={() => undefined}
              onRemove={handleRemove}
            />
          ))}
        </div>
      )}
    </section>
  );
}
