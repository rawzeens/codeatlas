import type { ScanProgressEvent } from "@/types/scanning";
import { Button } from "@/components/ui/Button";

type ScanProgressPanelProps = {
  progress: ScanProgressEvent;
  onCancel: () => void;
};

export function ScanProgressPanel({ progress, onCancel }: ScanProgressPanelProps) {
  return (
    <section className="space-y-4 rounded-md border border-border bg-surface p-5">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h2 className="text-sm font-semibold text-foreground">Scanning repository</h2>
          <p className="mt-1 text-sm text-muted">{progress.stageLabel}</p>
        </div>
        <Button variant="secondary" onClick={onCancel}>
          Cancel
        </Button>
      </div>

      <div
        role="progressbar"
        aria-valuenow={progress.percent}
        aria-valuemin={0}
        aria-valuemax={100}
        className="h-2 overflow-hidden rounded-full bg-elevated"
      >
        <div
          className="h-full bg-primary transition-all duration-150"
          style={{ width: `${progress.percent}%` }}
        />
      </div>

      <dl className="grid gap-2 text-sm text-muted sm:grid-cols-3">
        <div>
          <dt className="text-xs uppercase tracking-wide">Progress</dt>
          <dd className="mt-1 font-mono text-foreground">{progress.percent}%</dd>
        </div>
        <div>
          <dt className="text-xs uppercase tracking-wide">Files</dt>
          <dd className="mt-1 font-mono text-foreground">
            {progress.processedFiles} / {progress.totalFiles}
          </dd>
        </div>
        <div>
          <dt className="text-xs uppercase tracking-wide">Elapsed</dt>
          <dd className="mt-1 font-mono text-foreground">
            {(progress.elapsedMs / 1000).toFixed(1)}s
          </dd>
        </div>
      </dl>

      {progress.currentPath ? (
        <p className="truncate font-mono text-xs text-muted">{progress.currentPath}</p>
      ) : null}
    </section>
  );
}
