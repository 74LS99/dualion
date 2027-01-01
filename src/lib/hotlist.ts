/** Normalizes a favorite-folder shortcut to a single lowercase letter or digit. */
export function normalizeHotlistKey(raw: string): string {
  const key = raw.trim().toLowerCase();
  return /^[a-z0-9]$/.test(key) ? key : '';
}

/** Index of the favorite bound to `key`, or -1 when there is no match. */
export function hotlistIndexForKey(items: readonly { key?: string }[], key: string): number {
  const normalized = normalizeHotlistKey(key);
  if (!normalized) return -1;
  return items.findIndex((item) => normalizeHotlistKey(item.key ?? '') === normalized);
}
