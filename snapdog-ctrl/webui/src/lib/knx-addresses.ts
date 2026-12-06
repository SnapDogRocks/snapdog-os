/** Keep present empty entries until the user explicitly removes them. */
export function compactKnxValues<T extends object>(values: T): T | null {
  const entries = Object.entries(values as Record<string, string | null | undefined>)
    .filter(([, value]) => value !== null && value !== undefined);
  return entries.length > 0 ? Object.fromEntries(entries) as T : null;
}

export function getConfiguredKnxCount(values: object | null): number {
  if (!values) return 0;
  return Object.values(values).filter((value) => value !== null && value !== undefined).length;
}

export function hasMixedKnxGroupAddresses(
  global: object,
  globalKeys: readonly string[],
  zones: readonly { knx: object | null }[],
  clients: readonly { knx: object | null }[],
): boolean {
  const values = global as Record<string, unknown>;
  return globalKeys.some((key) => values[key] != null) ||
    zones.some((zone) => getConfiguredKnxCount(zone.knx) > 0) ||
    clients.some((client) => getConfiguredKnxCount(client.knx) > 0);
}
