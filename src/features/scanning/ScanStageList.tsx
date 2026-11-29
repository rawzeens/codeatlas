const STAGES = [
  "Discovering files",
  "Reading configuration",
  "Parsing source files",
  "Resolving dependencies",
  "Building graph",
  "Running diagnostics",
  "Saving index",
];

export function ScanStageList({ current }: { current?: string }) {
  return (
    <ol className="space-y-1 text-sm text-muted">
      {STAGES.map((stage) => (
        <li key={stage} className={stage === current ? "text-foreground font-medium" : undefined}>
          {stage}
        </li>
      ))}
    </ol>
  );
}
