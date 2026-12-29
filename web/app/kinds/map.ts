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
const covers = ({ spot: [x, y], high }: Omit<Card, "key">, other: Card): boolean => Math.abs(other.spot[0] - x) < WIDTH && y < other.spot[1] + other.high && other.spot[1] < y + high;
/** The end of the shortest of three columns. */
function atEnd(cards: readonly Card[]): Spot {
  const ends = [0, 1, 2].map((column) => Math.max(0, ...cards.filter(({ spot }) => Math.abs(spot[0] - column * STEP) < WIDTH).map(({ spot, high }) => spot[1] + high + GAP)));
  const column = ends.indexOf(Math.min(...ends));
  return [column * STEP, ends[column]!];
}

/** Where each card would stand if nobody had moved any. So a card that is moved leaves the others where they are. */
function homesOf(all: readonly KindShown[]): Card[] {
  const known = all.flatMap((one): Card[] => {
    const spot = FIRST.get(one.key);
    return spot ? [{ key: one.key, spot, high: heightOf(one) }] : [];
  });
  return all.reduce<Card[]>((cards, one) => {
    const high = heightOf(one);
    const first = known.find(({ key }) => key === one.key);
    // What was added to one of these kinds can make its card too high for its place.
    const rest = [...cards, ...known.filter(({ key }) => key !== one.key && !cards.some((card) => card.key === key))];
    return [...cards, first && !cards.some((card) => covers(first, card)) ? first : { key: one.key, spot: atEnd(rest), high }];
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

/** From a row of one card to the head of another. */
function pathOf([x, y]: Spot, down: number, [toX, toY]: Spot): string {
  const [start, end] = [y + down, toY + HEAD / 2];
  const line = (from: number, first: number, second: number, to: number) => `M${from} ${start}C${first} ${start} ${second} ${end} ${to} ${end}`;
  if (toX >= x + WIDTH) return line(x + WIDTH, x + WIDTH + 45, toX - 45, toX);
  if (toX + WIDTH <= x) return line(x, x - 45, toX + WIDTH + 45, toX + WIDTH);
  return line(x + WIDTH, x + WIDTH + 48, toX + WIDTH + 48, toX + WIDTH);
}

/** What leads from one kind to another, and which kinds make tasks. */
export function linesOf(all: readonly KindShown[], places: Places): MapLine[] {
  return all.flatMap((one) => {
    const spot = places.get(one.key);
    if (!spot) return [];
    const line = (to: string | null | undefined, down: number, isTask: boolean): MapLine[] => {
      const end = to && to !== one.key ? places.get(to) : undefined;
      return end ? [{ from: one.key, to: to!, isTask, path: pathOf(spot, down, end) }] : [];
    };
    const leads = one.has.flatMap(({ to }, at) => line(to, HEAD + 12 + at * ROW, false));
    const makes = one.does.some(({ on, makes_task }) => on && makes_task);
    return [...leads, ...(makes ? line(TASK, heightOf(one) - 14, true) : [])];
  });
}

export const sizeOf = (all: readonly KindShown[], places: Places): { wide: number; high: number } => ({
  wide: Math.max(0, ...[...places.values()].map(([x]) => x)) + WIDTH + 60,
  high: Math.max(0, ...all.map((one) => (places.get(one.key)?.[1] ?? 0) + heightOf(one))) + 20,
});
