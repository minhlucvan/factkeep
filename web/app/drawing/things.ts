import type { Graph, GraphLine, GraphThing } from "../../client/shapes.ts";
import { PLACE_DOTS, type DotColor, type Mark } from "../../design/drawing.tsx";
import { lookOf } from "../looks.ts";
import { lastPart, nameOf, placeName } from "../words.ts";

export type LineKind = GraphLine["kind"];
/** `from` holds an older version than the newest if the line is behind. It rests on `to`, links to it, or was made or approved by it. */
export type Line = { from: Thing; to: Thing; kind: LineKind; isBehind: boolean };
/** How something looks. It can be approved and out of date, and then the second counts, because of it someone has to look. */
export type State = "waits" | "apart" | "old" | "refused" | "approved" | "nobody" | "none";
/** A place with a colour of its own, and where its things gather on the map. */
export type GraphPlace = { key: string; name: string; dot: DotColor; x: number; y: number };

/** One thing with its lines, and where it stands in the drawing. The layout and the drawing move it, and nobody else. */
export type Thing = Omit<GraphThing, "place" | "id"> & {
  id: string;
  /** None, if it stands with all others. */
  place: GraphPlace | undefined;
  state: State;
  /** The sign that someone gave its page. Without one it is a dot. */
  mark?: Mark | undefined;
  out: Line[];
  in: Line[];
  /** How large it is on the map, by how much leads to it. */
  r: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  /** Where it is drawn just now, on its way to its place, and how far it has appeared, from 0 to 1. */
  nowX: number;
  nowY: number;
  seen: number;
  isPlaced: boolean;
};

/** Where the things of each place gather, the largest place first, and at the end all others. */
const SPOTS = [[-60, 10], [470, 170], [-560, -170], [120, 420], [-430, 330], [270, -250]] as const;
export const OTHERS = { x: 620, y: -250 };

export const isWho = ({ kind }: Pick<Thing, "kind">): boolean => kind === "agent" || kind === "person" || kind === "mandate";
export const needsLook = ({ state }: Pick<Thing, "state">): boolean => state === "waits" || state === "old";
/** The design has no colour for a no, and a page has yellow for it. Here yellow is what waits, so a no has one of its own.
 * Pink and blue are free as soon as the colours do not stand for places. */
export const STATE_DOT: Record<State, DotColor> = { approved: "approved", nobody: "nobody", waits: "waits", apart: "blue", refused: "pink", old: "old", none: "other" };
const stateOf = ({ standing, isApart, out_of_date: isOld }: GraphThing): State => (standing === "waits" && !isApart ? standing : isOld ? "old" : isApart ? "apart" : (standing ?? "none"));
/** Who has no page has no title, and a value has none either. For both the server gives the end of the address. */
function titleOf({ id, kind, key, title }: GraphThing): string {
  if (id === undefined && (kind === "person" || kind === "agent")) return nameOf(key);
  return kind === "value" && title === lastPart(key) ? placeName(key) : title;
}

function markOf({ key, icon }: Pick<GraphThing, "key" | "icon">): Mark | undefined {
  if (icon === undefined) return undefined;
  const { own, sign } = lookOf(key, { icon });
  return own === undefined ? { sign } : { own };
}

/** What of the things is drawn, and which of their lines. */
export type Drawn = { shown: ReadonlySet<Thing>; lines: readonly Line[] };
/** All of it. */
export const allOf = (things: readonly Thing[]): Drawn => ({ shown: new Set(things), lines: things.flatMap(({ out }) => out) });

/** The places that hold the most, in the order in which the side has them. A page beside the places is no place. */
function placesOf(things: readonly GraphThing[], known: readonly { key: string; name: string }[]): GraphPlace[] {
  const sizes = new Map<string, number>();
  for (const { key, kind, place } of things) if ((kind === "page" || kind === "value") && key.includes("/")) sizes.set(place, (sizes.get(place) ?? 0) + 1);
  const largest = [...sizes].sort(([one, more], [other, less]) => less - more || (one < other ? -1 : 1)).slice(0, SPOTS.length);
  const order = (key: string) => {
    const at = known.findIndex((one) => one.key === key);
    return at < 0 ? known.length : at;
  };
  return largest
    .map(([key], at) => ({ key, name: known.find((one) => one.key === key)?.name ?? placeName(key), dot: PLACE_DOTS[at]!, x: SPOTS[at]![0], y: SPOTS[at]![1] }))
    .sort((one, other) => order(one.key) - order(other.key));
}

/** Numbers that look like chance and are the same each time, so that the map is too. */
function chances(): () => number {
  let seed = 7;
  return () => (seed = (seed * 16807) % 2147483647) / 2147483647;
}

/** The things of an answer. `known` are the places as the side names them, and `before` is what was drawn until now: it
 * stays where it is. */
export function build({ things: sent, lines }: Pick<Graph, "things" | "lines">, known: readonly { key: string; name: string }[], before: readonly Thing[] = []): { things: Thing[]; places: GraphPlace[] } {
  const places = placesOf(sent, known);
  const chance = chances();
  const earlier = new Map(before.map((one) => [one.id, one]));
  const things = sent.map(({ id, place: placed, ...one }, at): Thing => {
    const place = places.find(({ key }) => key === placed);
    const [x, y] = [(place ?? OTHERS).x + chance() * 220 - 110, (place ?? OTHERS).y + chance() * 220 - 110];
    const name = id ?? `${one.kind} ${one.key}`;
    const was = earlier.get(name);
    const stood = was?.isPlaced ? { x: was.x, y: was.y, nowX: was.nowX, nowY: was.nowY, seen: was.seen, isPlaced: true } : { x, y, nowX: x, nowY: y, seen: 0, isPlaced: false };
    return { ...one, title: titleOf(sent[at]!), id: name, state: stateOf(sent[at]!), mark: markOf(one), place, out: [], in: [], r: 0, vx: 0, vy: 0, ...stood };
  });
  for (const { from: start, to: end, kind, behind = false } of lines) {
    const [from, to] = [things[start], things[end]];
    if (!from || !to) continue;
    const line = { from, to, kind, isBehind: behind };
    from.out.push(line);
    to.in.push(line);
  }
  for (const one of things) one.r = sizeOf(one);
  return { things, places };
}

function sizeOf(one: Thing): number {
  if (one.kind === "page") return 5 + Math.min(15, Math.sqrt(one.in.filter(isTie).length) * 3.1);
  return one.kind === "value" ? 8 : one.kind === "person" ? 12 : 9;
}

/** Who made or approved something does not say what belongs together. */
export const isTie = ({ kind }: Line): boolean => kind === "links" || kind === "rests";

/** All that rests on it, also over others. */
export function followsFrom(one: Thing): Set<Thing> {
  const found = new Set<Thing>();
  const next = [one];
  for (let here = next.pop(); here; here = next.pop()) {
    for (const { kind, from } of here.in) {
      if (kind !== "rests" || found.has(from) || from === one) continue;
      found.add(from);
      next.push(from);
    }
  }
  return found;
}

/** Whether a newer version is felt over this line: it holds an older one, or what it leads to is out of date itself. */
export const carriesOld = ({ kind, isBehind, to }: Line): boolean => kind === "rests" && (isBehind || !!to.out_of_date);

/** What rests on an older version of it, and all that rests on that. */
export function restsOnOlder(one: Thing): Set<Thing> {
  const direct = one.in.filter(({ kind, isBehind }) => kind === "rests" && isBehind).map(({ from }) => from);
  return new Set([...direct, ...direct.flatMap((next) => [...followsFrom(next)])].filter((next) => next !== one));
}

/** What has a newer version somewhere below it, the nearest first. */
export function changedBelow(one: Thing): Thing[] {
  const [seen, found] = [new Set([one]), new Set<Thing>()];
  for (const here of seen) {
    for (const { kind, isBehind, to } of here.out) {
      if (kind !== "rests") continue;
      if (isBehind) found.add(to);
      seen.add(to);
    }
  }
  return [...found];
}

/** What the colours say. */
export type ColorsBy = "place" | "standing";
/** What its colour stands for: the key of its place, or how it stands. */
export const groupOf = ({ place, state }: Pick<Thing, "place" | "state">, by: ColorsBy): string => (by === "standing" ? state : (place?.key ?? "other"));
export const dotOf = (one: Pick<Thing, "place" | "state">, by: ColorsBy = "place") => (by === "standing" || needsLook(one) ? STATE_DOT[one.state] : (one.place?.dot ?? "other"));
