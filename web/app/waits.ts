import type { Few, Graph, GraphThing, HandInShown, NeedsYes, Today, WaitsForMe } from "../client/shapes.ts";

/** What needs this person, the oldest first: what waits for a yes, and the steps of work that are theirs. */
export function needed({ yes, mine }: Today, decides: boolean): Few<NeedsYes | WaitsForMe> {
  const both = [decides ? yes : undefined, mine].filter((few) => few !== undefined);
  const list = both.flatMap((few): (NeedsYes | WaitsForMe)[] => few.list).sort((one, other) => Date.parse(one.at) - Date.parse(other.at));
  return { list, total: both.reduce((sum, { total }) => sum + total, 0), complete: both.every(({ complete }) => complete) };
}

/** What waits for an answer and not for a yes: words that name this person, and the pages that an agent would make. */
export const asksOf = ({ mentions = [], mentions_total = mentions.length, briefs = [] }: Pick<Today, "mentions" | "mentions_total" | "briefs">): number => mentions_total + briefs.length;

/** How many things wait for this person. The number at the side is the one that Today shows. `handed` are the files of a
 * space that somebody handed in, which the server names apart from Today. */
export const waitsForMe = (day: Today, decides: boolean, handed: readonly HandInShown[] = []): number => needed(day, decides).total + (decides ? (day.stopped?.total ?? 0) + handed.length : 0) + (day.questions?.total ?? 0) + asksOf(day);

const NONE: Few<NeedsYes> = { list: [], total: 0, complete: true };

/** The same answer, in which only that waits which waits in Today. A person who changed a page after their own yes, or put
 * something aside, is asked nothing about it there, and two screens must not say two things. */
export function withToday(graph: Graph, day: Today | undefined, decides: boolean): Graph {
  if (!day || !decides) return graph;
  const { yes = NONE, stopped = NONE, own = NONE, aside = [] } = day;
  const asks = new Map([...yes.list, ...stopped.list].map(({ key, title }) => [key, title]));
  const quiet = new Set([...own.list, ...aside].map(({ key }) => key));
  // Today names only the first ones. What it does not name, and does not say to be quiet, may be among the others.
  const isAll = yes.list.length >= yes.total && stopped.list.length >= stopped.total;
  const isApart = (key: string) => !asks.has(key) && (isAll || quiet.has(key));
  const seen = (one: GraphThing): GraphThing => {
    if (one.standing !== "waits") return one;
    if (isApart(one.key)) return { ...one, isApart: true };
    // The graph has only the end of the address for a value.
    return one.kind === "value" ? { ...one, title: asks.get(one.key) ?? one.title } : one;
  };
  return { ...graph, things: graph.things.map(seen) };
}

/** The values that somebody changed after a yes. Nobody is asked about them, so Today names them with both numbers, and the
 * graph says which were approved. What stands in Today already is not here. */
export function overYes(graph: Graph, day: Today | undefined, decides: boolean): { key: string; was: string; now: string }[] {
  const aside = new Set(day?.aside?.map(({ key }) => key));
  return withToday(graph, day, decides).things.flatMap(({ key, kind, isApart, value: was, waits_value: now }) => (kind === "value" && isApart && was !== undefined && now !== undefined && !aside.has(key) ? [{ key, was, now }] : []));
}
