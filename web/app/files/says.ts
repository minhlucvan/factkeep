import type { FileLook, LookedParagraph, NotShown, UnopenedWhy } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { many } from "../words.ts";
import { isMarked } from "./grid.ts";

const WHY: Record<UnopenedWhy, string> = {
  too_large: "This file is too large to show here.",
  locked: "This file has a password, so it cannot be shown here.",
  old: "This is an old kind of file, which cannot be shown here.",
  damaged: "This file is damaged, so it cannot be shown here.",
};
export const whyUnopened = (why?: UnopenedWhy): string => (why && WHY[why]) ?? "This file cannot be shown here.";

/** The server opens one file at a time. While it is busy with another, the app asks again by itself. */
export const isOpening = (why: unknown): boolean => why === undefined || (why instanceof Refusal && why.code === "busy");

/** What stands there instead of nothing at all. */
export function noWords({ kind, sheet, slides, paragraphs }: FileLook): string | undefined {
  if (kind !== "excel" && kind !== "word" && kind !== "powerpoint") return whyUnopened();
  return sheet !== undefined || slides?.length || paragraphs?.length ? undefined : "There are no words in this file.";
}

/** One and several of each. What is not in here is named by where it stands in the file. */
const CALLED: Partial<Record<NotShown["what"], readonly [string, string]>> = {
  comment: ["comment", "comments"],
  tracked_change: ["passage that a tracked change took out", "passages that tracked changes took out"],
  chart: ["chart", "charts"],
  picture: ["picture, sound or film", "pictures, sounds or films"],
  drawing: ["drawing", "drawings"],
  pivot: ["pivot table", "pivot tables"],
  file_inside: ["file inside", "files inside"],
  macro: ["macro", "macros"],
  link_outside: ["link that leads out", "links that lead out"],
};

function nameOf({ what, count, parts = [] }: NotShown): string {
  if (what === "no_result") return count === undefined ? "the results of formulas" : count === 1 ? "the result of 1 formula" : `the results of ${count.toLocaleString("en-GB")} formulas`;
  const called = CALLED[what];
  if (!called) return `other parts${parts.length ? ` (${parts.join(", ")})` : ""}`;
  return count === undefined ? called[1] : many(count, ...called);
}

/** What the file has and nobody sees here. Beside another version nobody can tell whether that changed as well, and whoever
 * says yes has to know it. */
export function notShown({ not_shown = [], not_compared }: Pick<FileLook, "not_shown" | "not_compared">, since?: number | null): string | undefined {
  const all = not_shown.map(nameOf);
  const last = all.pop();
  if (last === undefined) return undefined;
  const isOne = not_shown.length === 1 && not_shown[0]?.count === 1 && (not_shown[0].what === "no_result" || CALLED[not_shown[0].what] !== undefined);
  return `Not shown here: ${all.length ? `${all.join(", ")} and ` : ""}${last}.${since && not_compared === undefined ? ` ${isOne ? "It" : "They"} may have changed too.` : ""}`;
}

/** How many places are another than in the older version. */
export const changedIn = ({ sheets = [], cells = [], paragraphs = [] }: FileLook): number =>
  sheets.length ? sheets.reduce((sum, { changed = 0 }) => sum + changed, 0) : cells.filter(isMarked).length + paragraphs.filter(({ change }) => change).length;

/** Whether a person sees here what changed. A change that has no mark, such as another chart, is none of these. */
export const isChangeMarked = (file: FileLook, since: number | null | undefined): boolean => Boolean(since) && !file.unopened && file.not_compared === undefined && changedIn(file) > 0;

export const notCompared = ({ not_compared }: Pick<FileLook, "not_compared">, since: number): string | undefined =>
  not_compared === undefined ? undefined : not_compared === "new" ? `Version ${since} did not have this file.` : `Nobody can tell here what changed since version ${since}.`;

export type InCell = { row: number; column: number; all: LookedParagraph[] };
/** One paragraph, or a table with its rows. */
export type Piece = { one: LookedParagraph } | { rows: InCell[][]; first: LookedParagraph };

/** The paragraphs of one text in their order. Those of one table stand together. */
export function piecesOf(paragraphs: readonly LookedParagraph[]): Piece[] {
  const pieces: Piece[] = [];
  for (const one of paragraphs) {
    const { table } = one;
    if (!table) {
      pieces.push({ one });
      continue;
    }
    let last = pieces.at(-1);
    if (!last || !("rows" in last) || last.first.table?.number !== table.number || last.first.slide !== one.slide) {
      last = { rows: [], first: one };
      pieces.push(last);
    }
    // One that is gone comes with its place in the older version, so it can belong into a row that stands there already.
    let row = last.rows.find(([cell]) => cell?.row === table.row);
    if (!row) last.rows.push((row = []));
    const cell = row.find(({ column }) => column === table.column);
    if (cell) cell.all.push(one);
    else row.push({ row: table.row, column: table.column, all: [one] });
  }
  return pieces;
}
