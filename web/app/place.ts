import type { Commit, Places } from "../client/shapes.ts";
import { besidesOf, placesIn } from "./questions.ts";
import { useAnswer } from "./using.tsx";
import { parents } from "./words.ts";

type Listed = Places["places"][number];

/** What the lists say of one place. The pages that people put in order come first, wherever their names would stand, so
 * the beginning of the list is asked first. Only a page that is further down is looked for by its name. */
export function usePlace(key: string | null): { one: Listed | undefined; isKnown: boolean; why: unknown; isFresh: boolean; at: Commit | undefined } {
  const isIt = (one: Listed) => one.key === key;
  const first = useAnswer<Places>(key === null ? null : placesIn(parents(key).at(-1) ?? ""));
  const early = first.value?.places.find(isIt);
  const isFurther = first.value !== undefined && !early && first.value.places.length < first.value.total;
  const rest = useAnswer<Places>(isFurther && key !== null ? besidesOf(key) : null);
  const from = early || !isFurther ? first : rest;
  return { one: early ?? rest.value?.places.find(isIt), isKnown: first.value !== undefined && (!isFurther || rest.value !== undefined), why: first.why ?? rest.why, isFresh: from.isFresh, at: from.at };
}
