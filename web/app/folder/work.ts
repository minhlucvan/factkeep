import type { Column, Places, RowOf, RunLine, WorkStage } from "../../client/shapes.ts";
import type { Ask, Condition, View } from "../../views/view.ts";
import { nameOf, placeName } from "../words.ts";
import { columnOf, held, said, type Rows } from "./asked.ts";

/** How work stands comes from its steps, and nobody writes it on a page. */
const STANDS: Record<WorkStage, string> = { running: "Running", waits: "Waits for a person", done: "Done", stopped: "Stopped" };
const WORDS = Object.values(STANDS);
const STATUS: Column = { id: "status", name: "Status", called: "Status", kind: "status", choices: WORDS.map((word) => ({ id: word, word })) };
const STARTED: Column = { id: "started_by", name: "Started by", called: "Started by", kind: "who" };

export const VIEWS: readonly View[] = [
  { id: "all", name: "All", layout: "list" },
  { id: "board", name: "Board", layout: "board", by: "status" },
];

const rowOf = ({ run, started_by, started_at, work }: RunLine): RowOf[] =>
  work
    ? [{ id: work.page.id ?? run, key: work.page.key, version: work.page.version, title: work.title, opens: true, by: {}, at: started_at, icon: "list", color: "blue", ...(work.about && { about: work.about }), fields: { [STATUS.name]: STANDS[work.stage], [STARTED.name]: started_by } }]
    : [];

/** What else lies in a page that lists work. Work can be put below any page, and the pages that were there are still there.
 * A place without a page is a folder. */
export function othersIn(places: Places["places"], runs: readonly RunLine[]): RowOf[] {
  const works = new Set(runs.map(({ work }) => work?.page.key));
  return places.filter(({ key }) => !works.has(key)).map(({ key, page, written }) => {
    const { checked: _, ...own } = page ?? { icon: "folder", version: 0, by: {}, at: "" };
    return { ...own, key, title: page?.title ?? placeName(key, written), opens: page?.opens ?? true, fields: {} };
  });
}

/** The work in a list, as this view wants it. All of it comes with one answer, so nothing here is asked of the server. */
export function listOf(runs: readonly RunLine[], view: View, words = ""): Rows {
  // Here work stands in the order in which it was started. The server gives the last day first, and works of one day by chance.
  const every = runs.toReversed().toSorted((one, other) => Date.parse(one.started_at) - Date.parse(other.started_at)).flatMap(rowOf);
  const columns = [STATUS, { ...STARTED, values: [...new Set(runs.map(({ started_by }) => started_by))].sort() }];
  const valueOf = (row: RowOf, property: string | undefined): string => {
    const column = columnOf(columns, property);
    return column ? String(held(row.fields, column.name) ?? "") : property === undefined ? row.title : "";
  };
  const isAsked = (row: RowOf, { property, test, value, choice }: Ask): boolean => {
    const [has, wanted] = [valueOf(row, property), choice ?? value ?? ""];
    // Each work has both values, and there is no number or day among them.
    if (test === "is") return has === wanted;
    if (test === "is_not") return has !== wanted;
    if (test === "has") return has.toLowerCase().includes(wanted.toLowerCase());
    return test === "filled" && has !== "";
  };
  const fits = (row: RowOf, only: Condition): boolean => ("all" in only ? only.all.every((one) => fits(row, one)) : "any" in only ? only.any.some((one) => fits(row, one)) : "not" in only ? !fits(row, only.not) : isAsked(row, only));
  const looksFor = words.trim().toLowerCase();
  const hasWords = (row: RowOf) => [row.title, valueOf(row, STATUS.id), nameOf(valueOf(row, STARTED.id))].join(" ").toLowerCase().includes(looksFor);
  const rows = every.filter((row) => (!view.only || fits(row, view.only)) && hasWords(row));
  const order = view.sort ?? [];
  const compare = (one: RowOf, other: RowOf): number => {
    for (const { property, down } of order) {
      const by = valueOf(one, property).localeCompare(valueOf(other, property), "en", { numeric: true });
      if (by) return down ? -by : by;
    }
    return 0;
  };
  const sorted = order.length ? rows.toSorted(compare) : rows;
  const by = columnOf(columns, view.by);
  const names: (string | null)[] = !by ? [null] : by.id === STATUS.id ? WORDS : [...new Set(sorted.map((row) => valueOf(row, by.id)))].sort((one, other) => said(one, by.kind).localeCompare(said(other, by.kind)));
  const groups = names.map((name) => {
    const mine = by ? sorted.filter((row) => valueOf(row, by.id) === name) : sorted;
    return { name, count: mine.length, rows: mine };
  });
  return { groups: by ? groups : groups.filter(({ count }) => count > 0), many: groups.length, month: null, all: every.length, total: rows.length, columns, saw: null, view, collection: { format: 1, views: [...VIEWS] }, writes: false, upto: 0, complete: true };
}
