type StatusBadgeProps = {
  label: string;
  tone?: "success" | "warning" | "danger" | "info" | "muted";
};

const tones: Record<NonNullable<StatusBadgeProps["tone"]>, string> = {
  success: "bg-success",
  warning: "bg-warning",
  danger: "bg-danger",
  info: "bg-info",
  muted: "bg-muted",
};

export function StatusBadge({ label, tone = "success" }: StatusBadgeProps) {
  return (
    <span className="inline-flex items-center gap-1.5 rounded-md border border-border bg-elevated px-2 py-1 text-xs text-muted">
      <span aria-hidden className={`h-1.5 w-1.5 rounded-full ${tones[tone]}`} />
      {label}
    </span>
  );
}
