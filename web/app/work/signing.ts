import type { Commit, WorkAct } from "../../client/shapes.ts";
import type { Made } from "./says.ts";

/** One line that a person had before them. After an own choice of a place the answer of the server comes a moment later:
 * it counts from the commit `since` on. */
export type Seen = Made & { since?: Commit };
/** What is other than what was shown. `title` is the word of somebody else. */
export type Change = { key: string; title: string; did: string };

const didOf = (was: Seen | undefined, now: Made): string | undefined => {
  if (!was) return "is new here";
  if (was.what.version !== now.what.version) return "has a newer version";
  if (was.place !== now.place) return now.place === undefined ? "stays with this work now" : "goes to another place now";
  return undefined;
};

/** Compares the list that a person read with the newest one, which was read at `at`. A signature names only what was read,
 * so none can be given before `changes` is empty. */
export function changesIn(seen: readonly Seen[], newest: readonly Made[], at: Commit): { changes: Change[]; isComing: boolean } {
  if (seen.some(({ since = 0 }) => since > at)) return { changes: [], isComing: true };
  const before = new Map(seen.map((one) => [one.what.key, one]));
  const other = newest.flatMap((one) => {
    const did = didOf(before.get(one.what.key), one);
    return did ? [{ key: one.what.key, title: one.title, did }] : [];
  });
  const gone = seen.filter(({ what }) => !newest.some((one) => one.what.key === what.key)).map(({ what, title }) => ({ key: what.key, title, did: "is no longer part of this yes" }));
  return { changes: [...other, ...gone], isComing: false };
}

/** The same list after this person chose a place: they know of it, so nobody asks them to read it again. */
export const placedBy = (seen: readonly Seen[], { result, saw, place }: Pick<WorkAct["run.place"], "result" | "saw" | "place">, since: Commit): Seen[] =>
  seen.map((one) => {
    if (one.what.key !== result || one.what.version !== saw) return one;
    const { place: _, ...rest } = one;
    return { ...rest, since, ...(place !== undefined && { place }) };
  });
