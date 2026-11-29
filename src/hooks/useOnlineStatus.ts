/** CodeAtlas is offline-first; this always reports offline mode. */
export function useOnlineStatus() {
  return { offline: true as const };
}
