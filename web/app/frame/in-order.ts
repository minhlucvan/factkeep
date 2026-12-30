import type { ReactNode } from "react";

import { isMeant } from "./doable.ts";

/** What was found of one kind, with the names that it has. `does`: these are things to do and no pages. */
export type Group = { name: string; names: readonly string[]; does?: true; inside: ReactNode };

const small = (words: string): string => words.trim().toLowerCase();
/** Whether each of the words begins one of this name. */
export const hasAll = (name: string, words: string): boolean => small(words).split(/\s+/).every((word) => small(name).split(/[\s-]+/).some((one) => one.startsWith(word)));

/** Puts first what has exactly this name, then what one can do with a name that begins so, and then all else. A group without
 * anything is not there. */
export function inOrder(groups: readonly Group[], words: string): Group[] {
  const rank = ({ names, does }: Group): number => {
    if (!small(words)) return 0;
    if (names.some((name) => small(name) === small(words))) return 0;
    if (does) return names.some((name) => isMeant(words, name)) ? 1 : 3;
    return 2;
  };
  return groups.filter(({ names }) => names.length > 0).sort((one, other) => rank(one) - rank(other));
}
