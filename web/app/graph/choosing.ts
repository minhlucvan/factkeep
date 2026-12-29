import { followsFrom, groupOf, isTie, isWho, needsLook, type ColorsBy, type Drawn, type LineKind, type Thing } from "../drawing/index.ts";

export type Mode = "map" | "trace";
export const VIEWS = { all: "Everything", waits: "Waits for you", old: "Out of date", none: "Not approved yet", alone: "Not connected" } as const;
export type ViewName = keyof typeof VIEWS;
export type Beside = "value" | "task" | "who";

/** What a person chose to see, beside the view. */
export type Filters = {
  lines: Record<LineKind, boolean>;
  kinds: Record<Beside, boolean>;
  /** What the colours say. */
  by: ColorsBy;
  /** The colours that are hidden. */
  off: ReadonlySet<string>;
};
export const FIRST: Filters = { lines: { rests: true, links: true, made: false, approved: false }, kinds: { value: true, task: false, who: false }, by: "place", off: new Set() };

/** The kind that one can hide. A page is always there. */
export const besideOf = (one: Pick<Thing, "kind">): Beside | undefined => (isWho(one) ? "who" : one.kind === "value" || one.kind === "task" ? one.kind : undefined);

export const isOfKind = (one: Thing, { kinds }: Filters): boolean => {
  const beside = besideOf(one);
  return beside === undefined || kinds[beside];
};

/** The same choice, with this thing in it: whoever chooses something wants to see it. */
export function withThing(filters: Filters, one: Thing | undefined): Filters {
  if (!one) return filters;
  const beside = besideOf(one);
  const kinds = beside === undefined || filters.kinds[beside] ? filters.kinds : { ...filters.kinds, [beside]: true };
  const group = groupOf(one, filters.by);
  const off = filters.off.has(group) ? new Set([...filters.off].filter((name) => name !== group)) : filters.off;
  return kinds === filters.kinds && off === filters.off ? filters : { ...filters, kinds, off };
}

/** What is on the map in this view. If the chosen thing is not in it, all are shown. */
export function choose(things: readonly Thing[], wanted: Filters, view: ViewName, chosen?: Thing): Drawn {
  const filters = withThing(wanted, chosen);
  const base = new Set(things.filter((one) => isOfKind(one, filters) && !filters.off.has(groupOf(one, filters.by))));
  const between = (set: ReadonlySet<Thing>) => [...set].flatMap(({ out }) => out).filter(({ kind, to }) => filters.lines[kind] && set.has(to));
  const only = (is: (one: Thing) => boolean) => new Set([...base].filter(is));
  let shown = base;
  if (view === "waits") {
    // Whoever asks what waits also means an agent whose handbook does.
    shown = new Set(things.filter((one) => one.state === "waits" && (base.has(one) || (isWho(one) && !filters.off.has(groupOf(one, filters.by))))));
    for (const one of [...shown]) for (const next of followsFrom(one)) if (base.has(next)) shown.add(next);
  } else if (view === "old") {
    // All that rests on it is out of date too, so it is here by itself.
    shown = only((one) => !!one.out_of_date);
  } else if (view === "none") {
    shown = only(({ standing, isApart }) => standing === "nobody" || !!isApart);
  } else if (view === "alone") {
    const tied = new Set(between(base).flatMap(({ from, to }) => [from, to]));
    shown = only((one) => !tied.has(one));
  }
  if (chosen && !shown.has(chosen)) shown = base;
  return { shown, lines: between(shown) };
}

export const waitingOf = (shown: ReadonlySet<Thing>): number => [...shown].filter(({ state }) => state === "waits").length;
/** The number beside the name of a view. `total` is the number of Today: both show the same. */
export function countOf(things: readonly Thing[], filters: Filters, view: ViewName, total = 0): number {
  const { shown } = choose(things, filters, view);
  return view === "waits" ? Math.max(total, waitingOf(shown)) : shown.size;
}

/** What matches some words, the best first: a name that begins with them, then what much leads to. */
export function find(things: readonly Thing[], typed: string): Thing[] {
  const words = typed.trim().toLowerCase();
  if (!words) return [];
  const begins = ({ title }: Thing) => Number(title.toLowerCase().startsWith(words));
  return things
    .filter(({ title, key }) => `${title} ${key}`.toLowerCase().includes(words))
    .sort((one, other) => begins(other) - begins(one) || other.r - one.r)
    .slice(0, 9);
}

const tiesOf = (one: Thing): number => [...one.out, ...one.in].filter(isTie).length;
/** Who made something is tied to nothing that is drawn at first, and stands in a trace alone. */
const lastOf = (one: Thing): number => (isWho(one) ? 2 : one.kind === "task" ? 1 : 0);

/** Where a trace begins if nobody chose anything: at what needs a person, or else at the page or value with the most lines. */
export const beginning = (things: readonly Thing[]): Thing | undefined =>
  things.find(({ state }) => state === "waits") ?? things.find(needsLook) ?? [...things].sort((one, other) => lastOf(one) - lastOf(other) || tiesOf(other) - tiesOf(one))[0];
