import type { LookedCell } from "../../client/shapes.ts";

export type Spot = { row: number; column: number };

/** So many empty rows or columns stand there as they are. More of them say nothing, and the numbers show that they are left out. */
const GAP = 3;

/** What stands above a column: A, B, up to Z, and then AA. */
export function columnName(column: number): string {
  let [name, left] = ["", column];
  while (left > 0) {
    name = String.fromCharCode(65 + ((left - 1) % 26)) + name;
    left = Math.floor((left - 1) / 26);
  }
  return name;
}

/** The rows or columns to draw, by those that hold something. */
export function linesOf(used: Iterable<number>): number[] {
  const all: number[] = [];
  for (const one of [...new Set(used)].sort((a, b) => a - b)) {
    const last = all.at(-1) ?? 0;
    if (one - last <= GAP + 1) for (let empty = last + 1; empty < one; empty += 1) all.push(empty);
    all.push(one);
  }
  return all;
}

/** Whether somebody changed this cell. What only follows from another cell is no change of its own. */
export const isMarked = ({ change }: LookedCell): boolean => change !== undefined && change !== "follows";

const said = (shows: string | undefined, formula: string | undefined): string | undefined => (formula !== undefined ? `=${formula}` : shows);

/** All that is known of a cell, for the line above the sheet. */
export function whatOf({ shows, formula, change, was, was_formula }: LookedCell): string {
  const now = change === "gone" ? "Empty now" : (said(shows, formula) ?? "Empty");
  // Under the same formula only the result is another one.
  const before = change && change !== "new" ? (was_formula !== undefined ? `=${was_formula}` : was) : undefined;
  return before === undefined ? now : `${now}, ${before} before`;
}

/** Where a key leads to from here. */
export function step({ row, column }: Spot, key: string, rows: readonly number[], columns: readonly number[]): Spot | undefined {
  const [r, c] = [rows.indexOf(row), columns.indexOf(column)];
  const at = (down: number, right: number): Spot => ({ row: rows[Math.min(Math.max(down, 0), rows.length - 1)] ?? row, column: columns[Math.min(Math.max(right, 0), columns.length - 1)] ?? column });
  if (key === "ArrowDown") return at(r + 1, c);
  if (key === "ArrowUp") return at(r - 1, c);
  if (key === "ArrowRight") return at(r, c + 1);
  if (key === "ArrowLeft") return at(r, c - 1);
  if (key === "PageDown") return at(r + 15, c);
  if (key === "PageUp") return at(r - 15, c);
  if (key === "Home") return at(r, 0);
  return key === "End" ? at(r, columns.length - 1) : undefined;
}

/** The next cell that somebody changed, row by row. Behind the last one it begins again. */
export function nextChanged(cells: readonly LookedCell[], from: Spot | undefined): LookedCell | undefined {
  const all = cells.filter(isMarked).sort((a, b) => a.row - b.row || a.column - b.column);
  return all.find(({ row, column }) => !from || row > from.row || (row === from.row && column > from.column)) ?? all[0];
}
