import type { ReactNode } from "react";

type PanelProps = {
  title?: string;
  children: ReactNode;
  className?: string;
};

export function Panel({ title, children, className = "" }: PanelProps) {
  return (
    <section className={`rounded-md border border-border bg-surface p-5 ${className}`}>
      {title ? <h2 className="text-sm font-semibold text-foreground">{title}</h2> : null}
      <div className={title ? "mt-3" : undefined}>{children}</div>
    </section>
  );
}
