import type { LookedCell } from "../../client/shapes.ts";
import { columnName } from "./grid.ts";

/** What the letters of a file say, or nothing if it is no text. A `known` one is a text by its name, and then letters of an
 * older kind are guessed. */
export function textIn(bytes: Uint8Array, isKnown: boolean): { text: string; isGuessed?: true } | undefined {
  const wide = bytes[0] === 0xff && bytes[1] === 0xfe ? "utf-16le" : bytes[0] === 0xfe && bytes[1] === 0xff ? "utf-16be" : undefined;
  const read = (kind: string) => {
    try {
      const text = new TextDecoder(kind, { fatal: true }).decode(bytes);
      return text.includes("\0") ? undefined : text;
    } catch {
      return undefined;
    }
  };
  const text = read(wide ?? "utf-8");
  if (text !== undefined || wide || !isKnown) return text === undefined ? undefined : { text };
  const guessed = read("windows-1252");
  return guessed === undefined ? undefined : { text: guessed, isGuessed: true };
}

/** One line of a text, and what became of it. */
export type Line = { now: string; was?: undefined; change?: "new" } | { now: string; was: string; change: "changed" } | { now?: undefined; was: string; change: "gone" };

/** Above so many differences the middle is told as gone and new, which is as true and quick to find. */
const MOST_STEPS = 1_500;
const split = (text: string): string[] => text.split(/\r\n|\n/);

/** The lines of a text, with what is different from an older one. */
export function linesFrom(text: string, before?: string): Line[] {
  const now = split(text);
  if (before === undefined) return now.map((now) => ({ now }));
  const was = split(before);
  let [start, end] = [0, 0];
  while (start < now.length && start < was.length && now[start] === was[start]) start++;
  while (end < now.length - start && end < was.length - start && now.at(-1 - end) === was.at(-1 - end)) end++;
  const same = (all: readonly string[]): Line[] => all.map((now) => ({ now }));
  const middle: Line[] = [];
  let [gone, fresh]: [string[], string[]] = [[], []];
  const close = () => {
    // As many as before: each is most likely the same line in other words.
    if (gone.length === fresh.length) middle.push(...fresh.map((now, at): Line => ({ now, was: gone[at]!, change: "changed" })));
    else middle.push(...gone.map((was): Line => ({ was, change: "gone" })), ...fresh.map((now): Line => ({ now, change: "new" })));
    [gone, fresh] = [[], []];
  };
  for (const [is, line] of steps(was.slice(start, was.length - end), now.slice(start, now.length - end))) {
    if (is === "gone") gone.push(line);
    else if (is === "new") fresh.push(line);
    else {
      close();
      middle.push({ now: line });
    }
  }
  close();
  return [...same(now.slice(0, start)), ...middle, ...same(end ? now.slice(-end) : [])];
}

type Step = ["gone" | "new" | "same", string];
/** The shortest way from one text to the other, by the method of Myers. */
function steps(was: readonly string[], now: readonly string[]): Step[] {
  const most = Math.min(was.length + now.length, MOST_STEPS);
  const far = new Int32Array(2 * most + 3);
  const middle = most + 1;
  const kept: Int32Array[] = [];
  for (let count = 0; count <= most; count++) {
    kept.push(far.slice(middle - count - 1, middle + count + 2));
    for (let line = -count; line <= count; line += 2) {
      const isDown = line === -count || (line !== count && far[middle + line - 1]! < far[middle + line + 1]!);
      let x = isDown ? far[middle + line + 1]! : far[middle + line - 1]! + 1;
      while (x < was.length && x - line < now.length && was[x] === now[x - line]) x++;
      far[middle + line] = x;
      if (x >= was.length && x - line >= now.length) return back(was, now, kept);
    }
  }
  return [...was.map((line): Step => ["gone", line]), ...now.map((line): Step => ["new", line])];
}

function back(was: readonly string[], now: readonly string[], kept: readonly Int32Array[]): Step[] {
  const all: Step[] = [];
  let [x, y] = [was.length, now.length];
  for (let count = kept.length - 1; count >= 0; count--) {
    const far = (line: number) => kept[count]![line + count + 1]!;
    const line = x - y;
    const from = line === -count || (line !== count && far(line - 1) < far(line + 1)) ? line + 1 : line - 1;
    const [fromX, fromY] = count ? [far(from), far(from) - from] : [0, 0];
    while (x > fromX && y > fromY) {
      all.push(["same", was[x - 1]!]);
      x--;
      y--;
    }
    if (count) all.push(from > line ? ["new", now[y - 1]!] : ["gone", was[x - 1]!]);
    [x, y] = [fromX, fromY];
  }
  return all.reverse();
}

/** What two lines have in common at their ends, and what is different between. */
export function apartIn(was: string, now: string): { before: string; was: string; now: string; after: string } {
  // By whole signs, as half of one says nothing.
  const [a, b] = [[...was], [...now]];
  let [start, end] = [0, 0];
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  while (end < a.length - start && end < b.length - start && a.at(-1 - end) === b.at(-1 - end)) end++;
  const of = (all: readonly string[]) => all.slice(start, all.length - end).join("");
  return { before: a.slice(0, start).join(""), was: of(a), now: of(b), after: end ? a.slice(-end).join("") : "" };
}

const SEPARATORS = [",", ";", "\t"];
/** So many rows say what stands between the cells. */
const FIRST = 50;

/** What stands between the cells: what each of the first rows has as often. */
export function separatorIn(text: string): string {
  const counts = SEPARATORS.map((): number[] => [0]);
  let isQuoted = false;
  for (const sign of text) {
    if (sign === '"') isQuoted = !isQuoted;
    if (isQuoted) continue;
    if (sign === "\n") {
      if (counts[0]!.length === FIRST) break;
      for (const all of counts) all.push(0);
    }
    const at = SEPARATORS.indexOf(sign);
    if (at >= 0) counts[at]![counts[at]!.length - 1]!++;
  }
  const alike = counts.map((all) => (all[0] ? all.filter((one) => one === all[0]).length : 0));
  return SEPARATORS[alike.indexOf(Math.max(...alike))]!;
}

/** The rows of a table that is written as text. Nothing if its quotes do not fit: a table would then hide where a cell ends. */
export function rowsIn(text: string, separator: string): string[][] | undefined {
  const rows: string[][] = [];
  let row: string[] = [];
  let at = 0;
  while (at < text.length || row.length) {
    let cell = "";
    if (text[at] === '"') {
      for (at++; ; at += 2) {
        const end = text.indexOf('"', at);
        if (end < 0) return undefined;
        cell += text.slice(at, end);
        at = end;
        if (text[at + 1] !== '"') break;
        cell += '"';
      }
      at++;
    } else {
      const start = at;
      while (at < text.length && text[at] !== separator && text[at] !== "\n" && text[at] !== "\r") at++;
      cell = text.slice(start, at);
    }
    row.push(cell);
    if (text[at] === separator) {
      at++;
      continue;
    }
    if (at < text.length && text[at] !== "\n" && text[at] !== "\r") return undefined;
    at += text.startsWith("\r\n", at) ? 2 : 1;
    rows.push(row);
    row = [];
  }
  return rows;
}

const NUMBER = /^[-+]?(?!0\d)(\d{1,3}([.,' ]\d{3})+|\d+)([.,]\d+)?\s?%?$/;
/** A longer one is cut, as in a workbook. */
export const LONGEST = 20_000;

/** The cells that hold something or did before, row by row, as those of a workbook. */
export function cellsOf(rows: readonly (readonly string[])[], before?: readonly (readonly string[])[]): LookedCell[] {
  const cells: LookedCell[] = [];
  for (let row = 0; row < Math.max(rows.length, before?.length ?? 0); row++) {
    const [now, was] = [rows[row] ?? [], before?.[row] ?? []];
    for (let column = 0; column < Math.max(now.length, was.length); column++) {
      const [shows, old] = [now[column] ?? "", was[column] ?? ""];
      const change = !before || shows === old ? undefined : !old ? "new" : !shows ? "gone" : "changed";
      if (!shows && !change) continue;
      cells.push({
        at: `${columnName(column + 1)}${row + 1}`,
        row: row + 1,
        column: column + 1,
        ...(shows && { shows: shows.slice(0, LONGEST) }),
        ...(NUMBER.test(shows) && { is_value: true }),
        ...(change && { change }),
        ...(change && old && { was: old.slice(0, LONGEST) }),
        ...((shows.length > LONGEST || (change && old.length > LONGEST)) && { cut: true }),
      });
    }
  }
  return cells;
}

/** How many of these stand there after so many presses. Each part goes on until it is full. */
export function partOf<One>(all: readonly One[], parts: number, sizeOf: (one: One) => number, most: number): number {
  let at = 0;
  for (let part = 0; part < parts && at < all.length; part++) for (let size = 0; size < most && at < all.length; at++) size += sizeOf(all[at]!);
  return at;
}
