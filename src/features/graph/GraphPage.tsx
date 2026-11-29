import { useEffect, useState } from "react";
import { Link, useParams } from "react-router-dom";
import { Alert } from "@/components/ui/Alert";
import { GraphEmptyState } from "@/components/graph/GraphEmptyState";
import { GraphLoadingState } from "@/components/graph/GraphLoadingState";
import { GraphToolbar } from "@/features/graph/GraphToolbar";
import { GraphStatusBar } from "@/features/graph/GraphStatusBar";
import { getDependencyGraph, toAppError } from "@/lib/tauriGraph";
import type { AppError } from "@/types/app";
import type { GraphData } from "@/types/graph";

export function GraphPage() {
  const { repositoryId } = useParams();
  const [graph, setGraph] = useState<GraphData | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!repositoryId) {
      return;
    }
    let cancelled = false;
    setLoading(true);
    void getDependencyGraph(repositoryId)
      .then((data) => {
        if (!cancelled) {
          setGraph(data);
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setError(toAppError(err));
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [repositoryId]);

  if (error) {
    return <Alert title={error.message} description={error.suggestedAction} />;
  }
  if (loading) {
    return <GraphLoadingState />;
  }
  if (!graph || graph.nodes.length === 0) {
    return <GraphEmptyState />;
  }

  return (
    <section className="space-y-4">
      <div className="flex items-center justify-between gap-4">
        <Link
          to={`/repositories/${repositoryId}`}
          className="text-sm text-muted hover:text-foreground"
        >
          Back to overview
        </Link>
        <GraphToolbar
          onFit={() => undefined}
          onReset={() => undefined}
        />
      </div>
      <div className="min-h-[480px] rounded-md border border-border bg-surface p-4">
        <ul className="space-y-2 font-mono text-xs">
          {graph.nodes.map((node) => (
            <li key={node.id} className="flex justify-between gap-4">
              <span>{node.path}</span>
              <span className="text-muted">
                in {node.fanIn} · out {node.fanOut}
              </span>
            </li>
          ))}
        </ul>
      </div>
      <GraphStatusBar
        nodes={graph.nodes.length}
        edges={graph.edges.length}
        message="list layout until Cytoscape is wired"
      />
    </section>
  );
}
