import type { Few, Graph, GraphThing, NeedsYes, Today } from "../../client/shapes.ts";
import { waitsForMe } from "../waits.ts";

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

/** The number of Today, also with what is not on a map, such as a question. */
export const waitsIn = (day: Today | undefined, decides: boolean): number => (day && decides ? waitsForMe(day, decides) : 0);
