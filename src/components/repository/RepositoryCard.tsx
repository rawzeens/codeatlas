import { Button } from "@/components/ui/Button";
import { formatRelativePath } from "@/lib/formatting";
import type { RepositorySummary } from "@/types/repository";

type RepositoryCardProps = {
  repository: RepositorySummary;
  onOpen: (id: string) => void;
  onRemove: (id: string) => void;
  onRescan?: (id: string) => void;
  busy?: boolean;
};

export function RepositoryCard({
  repository,
  onOpen,
  onRemove,
  onRescan,
  busy = false,
}: RepositoryCardProps) {
  return (
    <article className="rounded-md border border-border bg-elevated p-4">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <h3 className="truncate text-sm font-semibold text-foreground">
            {repository.name}
          </h3>
          <p className="truncate font-mono text-xs text-muted">
            {formatRelativePath(repository.rootPath)}
          </p>
          <p className="text-xs text-muted">
            {repository.fileCount} files · {repository.warningCount} warnings
            {repository.lastScannedAt
              ? ` · scanned ${repository.lastScannedAt}`
              : " · not scanned yet"}
          </p>
        </div>
        <div className="flex shrink-0 gap-2">
          <Button
            variant="secondary"
            disabled={busy}
            onClick={() => onOpen(repository.id)}
          >
            Open
          </Button>
          {onRescan ? (
            <Button
              variant="secondary"
              disabled={busy}
              onClick={() => onRescan(repository.id)}
            >
              Rescan
            </Button>
          ) : null}
          <Button
            variant="ghost"
            disabled={busy}
            onClick={() => onRemove(repository.id)}
          >
            Remove
          </Button>
        </div>
      </div>
    </article>
  );
}
