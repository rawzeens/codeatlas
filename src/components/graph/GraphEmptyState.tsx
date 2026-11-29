import { EmptyState } from "@/components/ui/EmptyState";

export function GraphEmptyState() {
  return (
    <EmptyState
      title="No graph yet"
      description="Scan a repository to build its dependency graph."
    />
  );
}
