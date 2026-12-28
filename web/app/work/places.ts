import type { Look as Known, RowOf, RunLine } from "../../client/shapes.ts";
import type { Choice } from "../../design/choosing.tsx";
import { isColor, type Look } from "../../design/tile.tsx";
import { lookOf } from "../looks.ts";
import { isMandate, parents, placeName } from "../words.ts";

/** What lies below these has a place of its own at the side, and no result goes there. */
const APART = ["agents", "people", "journal", "skills", "sys"];

/** The pages below which a result can go, all at once. `runs` is all work, since neither a work nor its list
 * takes one. `every` has the names of the first places, if `rows` are only those that were found. */
export function placesFor(rows: readonly RowOf[], runs: readonly RunLine[], now: string | undefined, every: readonly RowOf[] = rows): Choice[] {
  const works = runs.flatMap(({ work }) => (work ? [work.page.key] : []));
  const lists = new Set(works.flatMap((key) => parents(key).at(-1) ?? []));
  const isOfWork = (key: string) => lists.has(key) || works.some((one) => key === one || key.startsWith(`${one}/`));
  const titles = new Map(every.map(({ key, title }) => [key, title]));
  return rows
    .filter(({ key, opens }) => opens && !APART.includes(key.split("/")[0]!) && !isMandate(key) && !isOfWork(key))
    .map((row) => {
      const [top] = parents(row.key);
      return { id: `page ${row.key}`, name: row.title, says: top === undefined ? "Space" : (titles.get(top) ?? placeName(top)), look: lookOf(row.key, row), isChosen: row.key === now };
    });
}

/** What a result looks like: as its page says, or else by what it is. The key of a draft is only a number. */
export function lookOfResult(key: string, page: Known = {}): Look {
  const { sign, own } = lookOf(key, page);
  const tone = page.color !== undefined && isColor(page.color) ? page.color : sign === "pic" ? "yellow" : sign === "sheet" ? "teal" : "grey";
  return { sign, tone, ...(own !== undefined && { own }) };
}
