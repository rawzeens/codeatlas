import { formatRelativePath } from "@/lib/formatting";

export function CodePath({ path }: { path: string }) {
  return <span className="font-mono text-xs text-muted">{formatRelativePath(path)}</span>;
}
