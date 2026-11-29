export function SymbolKindBadge({ kind }: { kind: string }) {
  return (
    <span className="rounded-md border border-border bg-elevated px-2 py-0.5 text-xs text-muted">
      {kind}
    </span>
  );
}
