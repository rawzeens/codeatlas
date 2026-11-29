import { useEffect, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { Alert } from "@/components/ui/Alert";
import { StatCard } from "@/components/ui/StatCard";
import { PageHeader } from "@/components/layout/PageHeader";
import { HealthScoreNote } from "@/features/overview/HealthScoreNote";
import { getRepositoryOverview, toAppError } from "@/lib/tauri";
import { formatCount } from "@/lib/formatting";
import type { AppError } from "@/types/app";
import type { RepositoryOverview } from "@/types/overview";

export function OverviewPage() {
  const { repositoryId } = useParams();
  const [overview, setOverview] = useState<RepositoryOverview | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    if (!repositoryId) {
      return;
    }
    let cancelled = false;
    void getRepositoryOverview(repositoryId)
      .then((result) => {
        if (!cancelled) {
          setOverview(result);
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setError(toAppError(err));
        }
      });
    return () => {
      cancelled = true;
    };
  }, [repositoryId]);

  if (error) {
    return <Alert title={error.message} description={error.suggestedAction} />;
  }

  if (!overview) {
    return <p className="text-sm text-muted">Loading overview…</p>;
  }

  return (
    <section className="space-y-8">
      <PageHeader
        title={overview.summary.name}
        description={overview.summary.rootPath}
      />

      <div className="flex flex-wrap gap-3 text-sm">
        <Link to="/" className="text-muted hover:text-foreground">
          Home
        </Link>
        <Link
          to={`/repositories/${overview.summary.id}/graph`}
          className="text-primary hover:text-primary-hover"
        >
          Dependency graph
        </Link>
      </div>

      <div className="grid gap-4 sm:grid-cols-3">
        <StatCard
          label="Source files"
          value={formatCount(overview.summary.fileCount)}
        />
        <StatCard
          label="Lines of code"
          value={formatCount(overview.linesOfCode)}
        />
        <StatCard
          label="Imports recorded"
          value={formatCount(overview.internalDependencyCount)}
        />
        <StatCard
          label="Parse failures"
          value={formatCount(overview.parseFailureCount)}
        />
        <StatCard
          label="Warnings"
          value={formatCount(overview.summary.warningCount)}
        />
      </div>

      <HealthScoreNote />

      <section className="rounded-md border border-border bg-surface p-5">
        <h2 className="text-sm font-semibold">Language breakdown</h2>
        <ul className="mt-3 space-y-2 text-sm">
          {overview.languageBreakdown.map((item) => (
            <li key={item.language} className="flex justify-between">
              <span className="text-muted">{item.language}</span>
              <span className="font-mono">{item.fileCount}</span>
            </li>
          ))}
        </ul>
      </section>

      <section className="rounded-md border border-border bg-surface p-5">
        <h2 className="text-sm font-semibold">Largest files</h2>
        <ul className="mt-3 space-y-2 font-mono text-xs">
          {overview.largestFiles.map((file) => (
            <li key={file.relativePath} className="flex justify-between gap-4">
              <span className="truncate text-muted">{file.relativePath}</span>
              <span>{file.lineCount} lines</span>
            </li>
          ))}
        </ul>
      </section>
    </section>
  );
}
