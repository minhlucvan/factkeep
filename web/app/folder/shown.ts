import type { Column, Doc, LeadsTo } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";
import type { View } from "../../views/view.ts";
import { withLayout, type Rows } from "./asked.ts";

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
/** Where links of a text lead, as the server says it. */
export type Links = Readonly<Record<string, LeadsTo>>;

const words = (value: unknown): string | null => (typeof value === "string" && value ? value : null);

export function partIn({ type, attrs = {} }: Pick<Doc, "type" | "attrs">): PartOf | undefined {
  const show = String(attrs["show"]);
  if (type !== "part" || !Object.hasOwn(SHOWS, show)) return undefined;
  const given = attrs["set"];
  const set = typeof given === "object" && given !== null ? Object.entries(given).filter((one): one is [string, string] => typeof one[1] === "string") : [];
  return { show: show as Shows, to: words(attrs["to"]) ?? "#", title: words(attrs["title"]) ?? "", kind: words(attrs["kind"]), view: words(attrs["view"]), whole: attrs["whole"] === true, ...(set.length && { set: Object.fromEntries(set) }) };
}

/** The key of the place that a part shows, or nothing if no page is there. A part that somebody put here a moment ago has
 * no answer yet, and says its key itself. */
export function leadsTo({ to }: Pick<PartOf, "to">, page: string, links: Links): string | null {
  if (to === "#") return page;
  if (Object.hasOwn(links, to)) return links[to]?.to ?? null;
  return to.startsWith("/") ? to.slice(1) : null;
}

/** Whether one of these parts shows the pages of this page, so that they need not stand below the text too. */
export const showsPages = (parts: readonly Doc[], page: string, links: Links): boolean =>
  parts.some((one) => {
    const part = partIn(one);
    return part !== undefined && part.show !== "tasks" && part.show !== "view" && leadsTo(part, page, links) === page;
  });

/** Whether each page that lies in a place has a line of its own in the text, so that a table of them would say it twice.
 * `putAt` knows where a link leads that was made a moment ago. */
export function namesAll(lines: readonly string[], links: Links, below: Rows, putAt: (link: string) => string | undefined): boolean {
  const here = new Set(below.groups.flatMap(({ rows }) => rows.map(({ key }) => key)));
  if (!here.size || here.size !== below.all || below.unreadable?.length) return false;
  const named = new Set(lines.map((link) => (Object.hasOwn(links, link) ? links[link]?.to : putAt(link))));
  return [...here].every((key) => named.has(key));
}

/** The ways to look at the pages of a place: its own, or the three that every place has. */
export const viewsHere = (own: readonly View[], isOwn: boolean, first?: View, columns: readonly Column[] = []): readonly View[] =>
  isOwn || !first
    ? own
    : [
        { ...first, name: "Table", layout: "table" },
        // A board takes the first property that makes groups.
        withLayout({ id: "", name: "Board", layout: "table" }, "board", columns),
        { id: "", name: "Gallery", layout: "gallery" },
      ];

/** The view that a part names, as an address says it. */
export const wantsView = ({ view }: Pick<PartOf, "view">): URLSearchParams => new URLSearchParams(view ? { view } : {});

/** What an address asks of a list, for one that keeps its view for itself. Some addresses have the place among it. */
export function queryIn(address: string): URLSearchParams {
  const all = new URLSearchParams(address.split("?")[1] ?? "");
  all.delete("in");
  return all;
}
