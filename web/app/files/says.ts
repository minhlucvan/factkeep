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
  if (!called) return parts.length ? many(parts.length, "other part") : "other parts";
  return count === undefined ? called[1] : many(count, ...called);
}

/** What the file has and nobody sees here. */
export function notShown({ not_shown = [] }: Pick<FileLook, "not_shown">): string | undefined {
  const all = not_shown.map(nameOf);
  const last = all.pop();
  if (last === undefined) return undefined;
  return `Not shown here: ${all.length ? `${all.join(", ")} and ` : ""}${last}.`;
}

/** The parts that nobody has a word for, by where each stands in the file. */
export const othersIn = ({ not_shown = [] }: Pick<FileLook, "not_shown">): string[] => not_shown.flatMap(({ what, parts = [] }) => (what === "no_result" || CALLED[what] ? [] : parts));

/** How many places are another than in the older version. */
export const changedIn = ({ sheets = [], cells = [], paragraphs = [] }: FileLook): number =>
  sheets.length ? sheets.reduce((sum, { changed = 0 }) => sum + changed, 0) : cells.filter(isMarked).length + paragraphs.filter(({ change }) => change).length;

/** Whether a part of a long text is still to come. What changed is counted for all sheets at once, and for a text only so
 * far as it is here. */
const isPart = ({ next, sheets = [] }: FileLook): boolean => next !== undefined && !sheets.length;

/** Whether all that changed is told here, by a mark or in words. Without `unseen_changes` nobody compared what is not shown. */
export const isAllTold = (file: FileLook, since: number | null | undefined): boolean =>
  Boolean(since) && !file.unopened && file.not_compared === undefined && file.unseen_changes !== undefined && (changedIn(file) > 0 || file.unseen_changes.length > 0 || !isPart(file));

type Unseen = NonNullable<FileLook["unseen_changes"]>[number];
/** In this order: what can do harm, leads away or was kept out of sight, and then the rest as the server has it. */
const FIRST: readonly Unseen["what"][] = ["macro", "link_outside", "hidden"];
const HIDDEN: Partial<Record<Unseen["change"], string>> = { new: "something is hidden now", gone: "something is no longer hidden" };
/** The words of `CALLED` that would not fit here. */
const UNSEEN = new Map<string, readonly [string, string]>([...Object.entries(CALLED), ["tracked_change", ["tracked change", "tracked changes"]]]);
const ELSE = "something else in the file";

function unseenOf({ what, change, count }: Unseen): string {
  if (what === "formatting") return "formatting changed";
  if (what === "hidden") return HIDDEN[change] ?? "what is hidden changed";
  const called = UNSEEN.get(what);
  if (!called) return ELSE;
  // Without a number it can be one of several, so nobody hears that all of them are gone.
  const name = count === undefined ? `some ${called[1]}` : many(count, ...called);
  return change === "new" || change === "gone" ? `${name} ${count === 1 ? "is" : "are"} ${change}` : `${name} changed`;
}

function unseenIn(all: readonly Unseen[]): string {
  const place = ({ what }: Unseen) => (FIRST.includes(what) ? FIRST.indexOf(what) : FIRST.length);
  const said = new Set(all.toSorted((one, two) => place(one) - place(two)).map(unseenOf));
  // It says the least, so it stands at the end.
  if (said.delete(ELSE)) said.add(ELSE);
  return [...said].join(", ");
}

/** What changed, in one line. `isOther` says that the file surely has other bytes than before. */
export function whatChanged(file: FileLook, since: number | null | undefined, isOther: boolean): string | undefined {
  if (!since || file.not_compared !== undefined) return undefined;
  const [changed, unseen] = [changedIn(file), file.unseen_changes];
  const more = unseen?.length ? `, but not shown here: ${unseenIn(unseen)}.` : undefined;
  if (!changed && more) return `Different from version ${since}${more}`;
  if (!changed && unseen && isOther && !isPart(file)) return "Saved again, without a change that you can see.";
  return `${changed ? many(changed, "change") : "No change"}${isPart(file) ? " so far" : ""} since version ${since}.${more ? ` Also different${more}` : ""}`;
}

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
