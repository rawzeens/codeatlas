import { Button } from "@/components/ui/Button";

type GraphToolbarProps = {
  onFit: () => void;
  onReset: () => void;
};

export function GraphToolbar({ onFit, onReset }: GraphToolbarProps) {
  return (
    <div className="flex flex-wrap gap-2">
      <Button variant="secondary" onClick={onFit}>Fit</Button>
      <Button variant="ghost" onClick={onReset}>Reset filters</Button>
    </div>
  );
}
