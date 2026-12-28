import { followsFrom, isWho, needsLook, STATE_DOT, type Line, type LineKind, type Thing } from "./things.ts";

export type Mode = "map" | "trace";
export const VIEWS = { all: "Everything", waits: "Needs a look", none: "Nobody looked yet", alone: "Not connected" } as const;
export type ViewName = keyof typeof VIEWS;
export type Beside = "value" | "task" | "who";

/** What a person chose to see, beside the view. */
export type Filters = {
  lines: Record<LineKind, boolean>;
  kinds: Record<Beside, boolean>;
  /** What the colours say. */
  by: "place" | "standing";
  /** The colours that are hidden. */
  off: ReadonlySet<string>;
};
export const FIRST: Filters = { lines: { rests: true, links: true, made: false, approved: false }, kinds: { value: true, task: false, who: false }, by: "place", off: new Set() };

/** The kind that one can hide. A page is always there. */
export const besideOf = (one: Pick<Thing, "kind">): Beside | undefined => (isWho(one) ? "who" : one.kind === "value" || one.kind === "task" ? one.kind : undefined);
/** What its colour stands for: the key of its place, or how it stands. */
export const groupOf = ({ place, state }: Pick<Thing, "place" | "state">, by: Filters["by"]): string => (by === "standing" ? state : (place?.key ?? "other"));
export const dotOf = (one: Pick<Thing, "place" | "state">, by: Filters["by"] = "place") => (by === "standing" || needsLook(one) ? STATE_DOT[one.state] : (one.place?.dot ?? "other"));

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

export type Chosen = { shown: Set<Thing>; lines: Line[] };

/** What is on the map in this view. If the chosen thing is not in it, all are shown. */
export function choose(things: readonly Thing[], wanted: Filters, view: ViewName, chosen?: Thing): Chosen {
  const filters = withThing(wanted, chosen);
  const base = new Set(things.filter((one) => isOfKind(one, filters) && !filters.off.has(groupOf(one, filters.by))));
  const between = (set: ReadonlySet<Thing>) => [...set].flatMap(({ out }) => out).filter(({ kind, to }) => filters.lines[kind] && set.has(to));
  const only = (is: (one: Thing) => boolean) => new Set([...base].filter(is));
  let shown = base;
  if (view === "waits") {
    shown = only(needsLook);
    for (const one of [...shown]) for (const next of followsFrom(one)) if (base.has(next)) shown.add(next);
  } else if (view === "none") {
    shown = only(({ standing }) => standing === "nobody");
  } else if (view === "alone") {
    const tied = new Set(between(base).flatMap(({ from, to }) => [from, to]));
    shown = only((one) => !tied.has(one));
  }
  if (chosen && !shown.has(chosen)) shown = base;
  return { shown, lines: between(shown) };
}

/** The number beside the name of a view. */
export function countOf(things: readonly Thing[], filters: Filters, view: ViewName): number {
  const { shown } = choose(things, filters, view);
  return view === "waits" ? [...shown].filter(needsLook).length : shown.size;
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

/** Where a trace begins if nobody chose anything: at what needs a person, or else where most leads to. */
export const beginning = (things: readonly Thing[]): Thing | undefined => things.find(({ standing }) => standing === "waits") ?? things.find(needsLook) ?? [...things].sort((one, other) => other.r - one.r)[0];
