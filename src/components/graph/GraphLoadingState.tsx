import { Spinner } from "@/components/ui/Spinner";

export function GraphLoadingState() {
  return (
    <div className="flex h-64 items-center justify-center rounded-md border border-border bg-surface">
      <Spinner label="Loading graph…" />
    </div>
  );
}
