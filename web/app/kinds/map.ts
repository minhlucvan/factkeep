import type { KindShown } from "../../client/shapes.ts";

/** Where a card stands, from the left and from the top. */
export type Spot = readonly [number, number];
export type Places = ReadonlyMap<string, Spot>;
export type MapLine = { from: string; to: string; isTask: boolean; path: string };

export const WIDTH = 210;
const [HEAD, ROW, STEP, GAP] = [42, 25, 290, 26];
const TASK = "types/task";
/** The kinds with Factkeep stand so that their lines are short. */
const FIRST = new Map<string, Spot>([
  [TASK, [290, 40]],
  ["types/project", [290, 345]],
  ["types/decision", [580, 0]],
  ["types/policy", [580, 205]],
  ["types/mandate", [580, 305]],
]);

export const heightOf = ({ has, works }: KindShown): number => HEAD + Math.max(1, has.length) * ROW + (works.length ? 34 : 8);

type Card = { key: string; spot: Spot; high: number };
type Point = readonly [number, number];
const covers = ({ spot: [x, y], high }: Omit<Card, "key">, other: Card): boolean => Math.abs(other.spot[0] - x) < WIDTH && y < other.spot[1] + other.high && other.spot[1] < y + high;
/** The ends of three columns. */
const endsOf = (cards: readonly Card[]): Spot[] => [0, 1, 2].map((column) => [column * STEP, Math.max(0, ...cards.filter(({ spot }) => Math.abs(spot[0] - column * STEP) < WIDTH).map(({ spot, high }) => spot[1] + high + GAP))]);
/** The end of the shortest of them. */
const atEnd = (cards: readonly Card[]): Spot => endsOf(cards).reduce((best, one) => (one[1] < best[1] ? one : best));

/** Those with Factkeep first, and then always the one that hangs together most with those before it. */
function inOrder(all: readonly KindShown[]): KindShown[] {
  const left = all.filter(({ key }) => !FIRST.has(key));
  const done = all.filter(({ key }) => FIRST.has(key));
  const leads = (one: KindShown, other: KindShown) => one.has.filter(({ to }) => to === other.key).length;
  // Nearly everything can lead to a kind with Factkeep, so that says little.
  const own = (one: KindShown) => done.filter(({ key }) => !FIRST.has(key)).reduce((sum, other) => sum + leads(one, other) + leads(other, one), 0);
  while (left.length) {
    const ties = left.map(own);
    done.push(...left.splice(ties.indexOf(Math.max(...ties)), 1));
  }
  return done;
}

/** A line may run past this many pixels of empty map before it costs as much as one that runs over another. */
const FAR = 900;
const isOver = ({ points }: Line, { spot: [x, y], high }: Omit<Card, "key">) => points.some(([toX, toY]) => toX > x && toX < x + WIDTH && toY > y && toY < y + high);
/** Which lines run over a card that is not theirs, and which over each other. */
export function crossingsOf(all: readonly KindShown[], places: Places): { cards: string[]; lines: string[] } {
  const lines = linesIn(all, places);
  const name = ({ from, to }: Line) => `${from} ${to}`;
  const cards = lines.flatMap((line) => all.filter(({ key }) => key !== line.from && key !== line.to && isOver(line, { spot: places.get(key)!, high: heightOf(all.find((one) => one.key === key)!) })).map(({ key }) => `${name(line)}: ${key}`));
  return { cards, lines: lines.flatMap((line, at) => lines.slice(at + 1).filter((other) => doCross(line.points, other.points)).map((other) => `${name(line)}, ${name(other)}`)) };
}

/** How badly a card would stand here: its lines run over other cards or over lines that are there already, or far. */
function costOf(card: Card, own: KindShown, cards: readonly Card[], all: readonly KindShown[], drawn: readonly Line[]): number {
  const spots = new Map([...cards, card].map(({ key, spot }) => [key, spot]));
  const lines = linesIn(all, spots).filter(({ from, to }) => from === own.key || to === own.key);
  const over = lines.reduce((sum, line) => sum + cards.filter((other) => other.key !== line.from && other.key !== line.to && isOver(line, other)).length + drawn.filter((other) => doCross(line.points, other.points)).length, 0);
  // Nobody wants a line of somebody else below their card either.
  const under = drawn.filter((line) => isOver(line, card)).length;
  const far = lines.reduce((sum, { points }) => sum + Math.hypot(points.at(-1)![0] - points[0]![0], points.at(-1)![1] - points[0]![1]), 0);
  return over + under + far / FAR + (card.spot[1] + card.high) / FAR;
}

/** Where each card would stand if nobody had moved any. So a card that is moved leaves the others where they are. */
function homesOf(all: readonly KindShown[]): Card[] {
  const known = all.flatMap((one): Card[] => {
    const spot = FIRST.get(one.key);
    return spot ? [{ key: one.key, spot, high: heightOf(one) }] : [];
  });
  return inOrder(all).reduce<Card[]>((cards, one) => {
    const high = heightOf(one);
    const first = known.find(({ key }) => key === one.key);
    // What was added to one of these kinds can make its card too high for its place.
    const rest = [...cards, ...known.filter(({ key }) => key !== one.key && !cards.some((card) => card.key === key))];
    if (first && !cards.some((card) => covers(first, card))) return [...cards, first];
    const drawn = linesIn(all, new Map(rest.map(({ key, spot }) => [key, spot])));
    const ends = endsOf(rest).map((spot): Card => ({ key: one.key, spot, high }));
    const costs = ends.map((card) => costOf(card, one, rest, all, drawn));
    return [...cards, ends[costs.indexOf(Math.min(...costs))]!];
  }, []);
}

/** Where each card stands: where somebody put it, or at its home. If a moved one stands there, it goes to an end. */
export function placesOf(all: readonly KindShown[]): Places {
  const placed: Card[] = all.flatMap((one) => (one.at ? [{ key: one.key, spot: one.at, high: heightOf(one) }] : []));
  const homes = homesOf(all).filter(({ key }) => !placed.some((card) => card.key === key));
  const free = homes.filter((home) => !placed.some((card) => covers(home, card)));
  placed.push(...free);
  for (const home of homes) if (!free.includes(home)) placed.push({ ...home, spot: atEnd(placed) });
  return new Map(placed.map(({ key, spot }) => [key, spot]));
}

/** From a row of one card to the head of another: where the curve begins, its two handles, and its end. */
function curveOf([x, y]: Spot, down: number, [toX, toY]: Spot): readonly [Point, Point, Point, Point] {
  const [start, end] = [y + down, toY + HEAD / 2];
  const line = (from: number, first: number, second: number, to: number) => [[from, start], [first, start], [second, end], [to, end]] as const;
  if (toX >= x + WIDTH) return line(x + WIDTH, x + WIDTH + 45, toX - 45, toX);
  if (toX + WIDTH <= x) return line(x, x - 45, toX + WIDTH + 45, toX + WIDTH);
  return line(x + WIDTH, x + WIDTH + 48, toX + WIDTH + 48, toX + WIDTH);
}

const PARTS = 16;
/** Points on a curve, near enough to say what it runs over. */
const pointsOn = ([a, b, c, d]: ReturnType<typeof curveOf>): Point[] =>
  Array.from({ length: PARTS + 1 }, (_, part) => {
    const at = part / PARTS;
    const on = (way: 0 | 1) => (1 - at) ** 3 * a[way] + 3 * (1 - at) ** 2 * at * b[way] + 3 * (1 - at) * at ** 2 * c[way] + at ** 3 * d[way];
    return [on(0), on(1)] as const;
  });

const side = ([ax, ay]: Point, [bx, by]: Point, [x, y]: Point): number => Math.sign((bx - ax) * (y - ay) - (by - ay) * (x - ax));
/** Whether two lines run over each other. Those that only end at the same place do not. */
export const doCross = (one: readonly Point[], other: readonly Point[]): boolean =>
  one.slice(1).some((b, at) => {
    const a = one[at]!;
    return other.slice(1).some((d, to) => {
      const c = other[to]!;
      return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
    });
  });

type Line = MapLine & { points: readonly Point[] };
const linesIn = (all: readonly KindShown[], places: Places): Line[] => curves(all, places).map(({ curve, ...line }) => ({ ...line, points: pointsOn(curve) }));

/** What leads from one kind to another, and which kinds make tasks. */
export const linesOf = (all: readonly KindShown[], places: Places): MapLine[] => curves(all, places).map(({ curve: _, ...line }) => line);

function curves(all: readonly KindShown[], places: Places): (MapLine & { curve: ReturnType<typeof curveOf> })[] {
  return all.flatMap((one) => {
    const spot = places.get(one.key);
    if (!spot) return [];
    const line = (to: string | null | undefined, down: number, isTask: boolean) => {
      const end = to && to !== one.key ? places.get(to) : undefined;
      if (!end) return [];
      const curve = curveOf(spot, down, end);
      const [start, ...others] = curve.map((point) => point.join(" "));
      return [{ from: one.key, to: to!, isTask, path: `M${start}C${others.join(" ")}`, curve }];
    };
    const leads = one.has.flatMap(({ to }, at) => line(to, HEAD + 12 + at * ROW, false));
    const makes = one.does.some(({ on, makes_task }) => on && makes_task);
    return [...leads, ...(makes ? line(TASK, heightOf(one) - 14, true) : [])];
  });
}

export const sizeOf = (all: readonly KindShown[], places: Places): { wide: number; high: number } => ({
  wide: Math.max(0, ...[...places.values()].map(([x]) => x), ...linesIn(all, places).flatMap(({ points }) => points.map(([x]) => Math.ceil(x) - WIDTH + 4))) + WIDTH,
  high: Math.max(0, ...all.map((one) => (places.get(one.key)?.[1] ?? 0) + heightOf(one))),
});
