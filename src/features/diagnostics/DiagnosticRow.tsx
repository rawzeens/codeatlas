import type { DiagnosticItem } from "@/types/diagnostics";
import { CodePath } from "@/components/ui/CodePath";

export function DiagnosticRow({ item }: { item: DiagnosticItem }) {
  return (
    <article className="grid gap-1 border-b border-border py-3 sm:grid-cols-[100px_1fr_auto]">
      <p className="text-xs uppercase tracking-wide text-muted">{item.severity}</p>
      <div>
        <h3 className="text-sm font-medium text-foreground">{item.title}</h3>
        <p className="mt-1 text-sm text-muted">{item.message}</p>
      </div>
      {item.fileId ? <CodePath path={item.fileId} /> : null}
    </article>
  );
}
