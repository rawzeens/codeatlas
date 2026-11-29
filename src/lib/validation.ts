export function isNonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

export function hasSupportedSourceExtension(fileName: string): boolean {
  return /\.(ts|tsx|js|jsx|mjs|cjs)$/i.test(fileName);
}
