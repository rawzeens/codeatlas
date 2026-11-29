import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { EmptyState } from "@/components/ui/EmptyState";
import { Button } from "@/components/ui/Button";
import { StatCard } from "@/components/ui/StatCard";
import { Alert } from "@/components/ui/Alert";
import { RepositoryCard } from "@/components/repository/RepositoryCard";
import { ScanProgressPanel } from "@/features/scanning/ScanProgressPanel";
import { getAppInfo, getDatabaseStatus, toAppError } from "@/lib/tauri";
import { useRepositoryWorkflow } from "@/hooks/useRepositoryWorkflow";
import type { AppInfo, DatabaseStatus } from "@/types/app";

export function WelcomePage() {
  const navigate = useNavigate();
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [db, setDb] = useState<DatabaseStatus | null>(null);
  const {
    items,
    loading,
    error,
    progress,
    scanning,
    refresh,
    openRepository,
    rescan,
    remove,
    cancelActiveScan,
  } = useRepositoryWorkflow();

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
        await refresh();
      } catch (err) {
        if (!cancelled) {
          console.error(toAppError(err));
        }
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, [refresh]);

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
        <Button
          onClick={() => {
            void openRepository().then((summary) => {
              if (summary) {
                navigate(`/repositories/${summary.id}`);
              }
            });
          }}
          disabled={loading || scanning}
        >
          {loading || scanning ? "Working…" : "Open Repository"}
        </Button>
        <p className="self-center text-sm text-muted">
          Choose a local folder. Source files are never modified.
        </p>
      </div>

      {error ? (
        <Alert
          title={error.message}
          description={error.suggestedAction}
          tone={error.code === "SCAN_CANCELLED" ? "warning" : "danger"}
        />
      ) : null}

      {progress ? (
        <ScanProgressPanel
          progress={progress}
          onCancel={() => void cancelActiveScan()}
        />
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
        <StatCard label="Indexed repositories" value={String(items.length)} />
      </div>

      {items.length === 0 ? (
        <EmptyState
          title="Recent repositories"
          description="No repositories yet. Open a local TypeScript or JavaScript project to get started."
        />
      ) : (
        <div className="space-y-3">
          <h2 className="text-sm font-semibold text-foreground">
            Recent repositories
          </h2>
          {items.map((repository) => (
            <RepositoryCard
              key={repository.id}
              repository={repository}
              onOpen={(id) => navigate(`/repositories/${id}`)}
              onRemove={(id) => void remove(id)}
              onRescan={(id) => void rescan(id)}
              busy={scanning}
            />
          ))}
        </div>
      )}
    </section>
  );
}
