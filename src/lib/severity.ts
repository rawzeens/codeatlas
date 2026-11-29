import type { Severity } from "@/types/diagnostics";

export function severityLabel(severity: Severity): string {
  return severity.toUpperCase();
}
