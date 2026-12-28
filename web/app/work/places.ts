import type { RowOf, RunLine } from "../../client/shapes.ts";
import type { Choice } from "../../design/choosing.tsx";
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

export { lookOfResult } from "../looks.ts";
