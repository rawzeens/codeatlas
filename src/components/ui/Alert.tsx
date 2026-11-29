type AlertProps = {
  title: string;
  description?: string;
  tone?: "danger" | "warning" | "info";
};

const tones = {
  danger: "border-danger/40 bg-danger/10 text-danger",
  warning: "border-warning/40 bg-warning/10 text-warning",
  info: "border-info/40 bg-info/10 text-info",
};

export function Alert({ title, description, tone = "danger" }: AlertProps) {
  return (
    <div role="alert" className={`rounded-md border px-4 py-3 text-sm ${tones[tone]}`}>
      <p className="font-medium">{title}</p>
      {description ? <p className="mt-1 text-muted">{description}</p> : null}
    </div>
  );
}
