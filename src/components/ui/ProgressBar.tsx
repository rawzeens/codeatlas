type ProgressBarProps = {
  value: number;
};

export function ProgressBar({ value }: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, value));
  return (
    <div
      role="progressbar"
      aria-valuenow={clamped}
      aria-valuemin={0}
      aria-valuemax={100}
      className="h-2 overflow-hidden rounded-full bg-elevated"
    >
      <div
        className="h-full bg-primary transition-all duration-150"
        style={{ width: `${clamped}%` }}
      />
    </div>
  );
}
