export function formatCount(value: number): string {
  return new Intl.NumberFormat("en-US").format(value);
}

export function formatRelativePath(path: string): string {
  return path.replace(/\\/g, "/");
}
