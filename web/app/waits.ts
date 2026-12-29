import type { Few, NeedsYes, Today, WaitsForMe } from "../client/shapes.ts";

/** What needs this person, the oldest first: what waits for a yes, and the steps of work that are theirs. */
export function needed({ yes, mine }: Today, decides: boolean): Few<NeedsYes | WaitsForMe> {
  const both = [decides ? yes : undefined, mine].filter((few) => few !== undefined);
  const list = both.flatMap((few): (NeedsYes | WaitsForMe)[] => few.list).sort((one, other) => Date.parse(one.at) - Date.parse(other.at));
  return { list, total: both.reduce((sum, { total }) => sum + total, 0), complete: both.every(({ complete }) => complete) };
}

/** How many things wait for this person. The number at the side is the one that Today shows. */
export const waitsForMe = (day: Today, decides: boolean): number => needed(day, decides).total + (decides ? (day.stopped?.total ?? 0) : 0) + (day.questions?.total ?? 0);
