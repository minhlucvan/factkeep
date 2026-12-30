import type { Doc } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";

/** What a part of a text can show of a place. The words are those of `crates/core/src/editing/shown.rs`. */
export type Shows = "table" | "tasks" | "pages" | "view";
export const SHOWS: Record<Shows, { name: string; sign: SignName }> = {
  table: { name: "Table", sign: "table" },
  tasks: { name: "Tasks", sign: "list" },
  pages: { name: "Pages", sign: "doc" },
  view: { name: "View", sign: "gallery" },
};

/** A part of a text that shows other pages. `to` is the address of the place, and `#` is the page itself. With `view` it is
 * the address of a view, and `set` is what this page alone sets there. */
export type PartOf = { show: Shows; to: string; title: string; kind: string | null; view: string | null; whole: boolean; set?: Readonly<Record<string, string>> | undefined };

const words = (value: unknown): string | null => (typeof value === "string" && value ? value : null);

export function partIn({ type, attrs = {} }: Pick<Doc, "type" | "attrs">): PartOf | undefined {
  const show = String(attrs["show"]);
  if (type !== "part" || !Object.hasOwn(SHOWS, show)) return undefined;
  const given = attrs["set"];
  const set = typeof given === "object" && given !== null ? Object.entries(given).filter((one): one is [string, string] => typeof one[1] === "string") : [];
  return { show: show as Shows, to: words(attrs["to"]) ?? "#", title: words(attrs["title"]) ?? "", kind: words(attrs["kind"]), view: words(attrs["view"]), whole: attrs["whole"] === true, ...(set.length && { set: Object.fromEntries(set) }) };
}
