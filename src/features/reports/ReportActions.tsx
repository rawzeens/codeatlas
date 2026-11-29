import { Button } from "@/components/ui/Button";

type ReportActionsProps = {
  onExportJson: () => void;
  onExportHtml: () => void;
  disabled?: boolean;
};

export function ReportActions({
  onExportJson,
  onExportHtml,
  disabled,
}: ReportActionsProps) {
  return (
    <div className="flex flex-wrap gap-2">
      <Button variant="secondary" disabled={disabled} onClick={onExportJson}>
        Export JSON
      </Button>
      <Button variant="secondary" disabled={disabled} onClick={onExportHtml}>
        Export HTML
      </Button>
    </div>
  );
}
