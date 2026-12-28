/** Where a page goes in its list: right after the page with this id, or to the top. */
export type Goes = { after: string | null };
type One = { key: string; page: { id?: string } | null };

/** Where the page stands after it went right before or right after another one. Nothing, if it stands there already, or if
 * nobody can say it to the server: a folder without a page has no id. `isTop` is whether the list begins with these. */
export function toOther(all: readonly One[], key: string, other: string, isAfter: boolean, isTop: boolean): Goes | undefined {
  if (key === other || !all.find((one) => one.key === key)?.page?.id) return undefined;
  const rest = all.filter((one) => one.key !== key);
  const at = rest.findIndex((one) => one.key === other);
  if (at < 0) return undefined;
  const before = rest[isAfter ? at : at - 1];
  if (all[all.findIndex((one) => one.key === key) - 1]?.key === before?.key) return undefined;
  if (!before) return isTop ? { after: null } : undefined;
  return before.page?.id ? { after: before.page.id } : undefined;
}

/** One step up or down. */
export function step(all: readonly One[], key: string, by: -1 | 1, isTop: boolean): Goes | undefined {
  const other = all[all.findIndex((one) => one.key === key) + by];
  return other && toOther(all, key, other.key, by === 1, isTop);
}

/** Where it goes to stand as it stood before. */
export function wayBack(all: readonly One[], key: string, isTop: boolean): Goes | undefined {
  const at = all.findIndex((one) => one.key === key);
  const before = all[at - 1];
  if (!before) return isTop ? { after: null } : undefined;
  return before.page?.id ? { after: before.page.id } : undefined;
}

/** The keys in their order after that. */
export function placed(all: readonly One[], key: string, { after }: Goes): string[] {
  const rest = all.filter((one) => one.key !== key);
  const at = after === null ? 0 : rest.findIndex((one) => one.page?.id === after) + 1;
  return [...rest.slice(0, at).map((one) => one.key), key, ...rest.slice(at).map((one) => one.key)];
}
