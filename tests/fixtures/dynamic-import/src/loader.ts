export async function loadHelpers() {
  const mod = await import("./helpers");
  return mod.help();
}
