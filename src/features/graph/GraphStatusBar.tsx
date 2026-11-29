type GraphStatusBarProps = {
  nodes: number;
  edges: number;
  message?: string;
};

export function GraphStatusBar({ nodes, edges, message }: GraphStatusBarProps) {
  return (
    <footer className="border-t border-border bg-surface px-4 py-2 text-xs text-muted">
      Status: {nodes} nodes · {edges} edges{message ? ` · ${message}` : ""}
    </footer>
  );
}
