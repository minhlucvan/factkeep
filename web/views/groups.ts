import type { Held } from "../client/shapes.ts";

/** A page in a view, and pages that stand together. The server picks and sorts them. */
export type Row = { key: string; fields: Record<string, Held> };
export type Group<One extends Row = Row> = { name: string | null; count: number; rows: One[] };

const values = (held: Held | undefined): string[] => {
  if (held === undefined || held === null || held === "") return [];
  if (typeof held === "string") return [held];
  return Array.isArray(held) ? held : [held.as_is];
};

/** The groups with a value that a person changed just now, until the server answers.
 *
 * Only its group changes at once. Whether the page still belongs into the view, and where it stands in the order, is
 * for the server to say: a second answer here could be another one. */
export function withChange<One extends Row>(groups: Group<One>[], by: string | undefined, key: string, field: string, now: Held): Group<One>[] {
  const old = groups.flatMap((group) => group.rows).find((row) => row.key === key);
  if (!old) return groups;
  const row = { ...old, fields: { ...old.fields, [field]: now } };
  if (field !== by) {
    return groups.map((group) => ({ ...group, rows: group.rows.map((one) => (one.key === key ? row : one)) }));
  }
  const names = new Set<string | null>(values(now));
  if (names.size === 0) names.add(null);
  const moved = groups.map((group) => {
    const at = group.rows.findIndex((one) => one.key === key);
    if (names.delete(group.name)) {
      // At the top, where the person sees it, however long the group is.
      return at < 0
        ? { ...group, count: group.count + 1, rows: [row, ...group.rows] }
        : { ...group, rows: group.rows.with(at, row) };
    }
    return at < 0 ? group : { ...group, count: group.count - 1, rows: group.rows.toSpliced(at, 1) };
  });
  // A value that no page had. The group of those without a value stays the last one.
  const added = [...names].map((name) => ({ name, count: 1, rows: [row] }));
  const last = moved.at(-1)?.name === null ? moved.length - 1 : moved.length;
  return moved.toSpliced(last, 0, ...added);
}
