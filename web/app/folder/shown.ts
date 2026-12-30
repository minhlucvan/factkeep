import type { Column, Doc, LeadsTo } from "../../client/shapes.ts";
import type { View } from "../../views/view.ts";
import { withLayout, type Rows } from "./asked.ts";
import { partIn, type PartOf } from "../part-in.ts";

export { partIn, SHOWS, type PartOf, type Shows } from "../part-in.ts";

/** Where links of a text lead, as the server says it. */
export type Links = Readonly<Record<string, LeadsTo>>;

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
