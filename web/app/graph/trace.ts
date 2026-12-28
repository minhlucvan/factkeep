import type { LineKind, State, Thing } from "./things.ts";

/** A place in the trace: the column, with the chosen thing in 0, and the height. */
export type Card = { column: number; y: number };
export type Trace = {
  cards: Map<Thing, Card>;
  heads: (Card & { says: string })[];
  /** What a column does not show yet, and the name under which it is asked for. */
  more: (Card & { count: number; id: string })[];
};

const STEPS = 3;
const MOST = 8;
const ALL = 60;
const HEIGHT = 62;
const URGENT: State[] = ["old", "waits", "refused", "approved", "nobody", "none"];

/** What this one rests on to the left, and what follows from it to the right. */
export function trace(chosen: Thing, shown: ReadonlySet<Thing>, lines: Readonly<Record<LineKind, boolean>>, opened: ReadonlySet<string>): Trace {
  const found: Trace = { cards: new Map([[chosen, { column: 0, y: 0 }]]), heads: [], more: [] };
  for (const way of [-1, 1] as const) {
    let row = [chosen];
    for (let step = 1; step <= STEPS && row.length; step++) {
      const next = new Set<Thing>();
      for (const one of row) {
        for (const line of way < 0 ? one.out : one.in) {
          const other = way < 0 ? line.to : line.from;
          if (lines[line.kind] && shown.has(other) && !found.cards.has(other)) next.add(other);
        }
      }
      const sorted = [...next].sort((one, other) => URGENT.indexOf(one.state) - URGENT.indexOf(other.state) || other.in.length - one.in.length || one.title.localeCompare(other.title));
      const column = way * step;
      const id = `${chosen.id} ${column}`;
      row = sorted.slice(0, opened.has(id) ? ALL : MOST);
      const count = sorted.length - row.length;
      const middle = (row.length + (count ? 1 : 0) - 1) / 2;
      for (const [at, one] of row.entries()) found.cards.set(one, { column, y: (at - middle) * HEIGHT });
      if (count) found.more.push({ column, y: middle * HEIGHT, count, id });
      if (row.length) found.heads.push({ column, y: -middle * HEIGHT - 48, says: way < 0 ? (step === 1 ? "What it rests on" : "Below that") : step === 1 ? "What follows from it" : "And from that" });
    }
  }
  return found;
}
