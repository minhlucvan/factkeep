import type { Column, Held, KindShown } from "../../client/shapes.ts";

/** Whether its values are pages, or people and agents. These are picked from a list, because nobody knows their keys. */
export const isPicked = ({ kind }: Pick<Column, "kind">): boolean => kind === "page" || kind === "who";

/** The kind of the pages that this property leads to, if there is one. Two kinds can have a property with the same id. */
export function kindFor(kinds: readonly KindShown[], { id }: Pick<Column, "id">): string | undefined {
  const all = new Set(kinds.flatMap(({ has }) => has.filter((one) => one.id === id).map(({ to }) => to ?? undefined)));
  return all.size === 1 ? [...all][0] : undefined;
}

const simple = (words: string): string => words.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** Those whose name has each of these words, or the beginning of it. */
export function narrowed<One extends { name: string }>(all: readonly One[], words: string): One[] {
  const asked = simple(words).split(/\s+/).filter(Boolean);
  return all.filter(({ name }) => asked.every((word) => simple(name).includes(word)));
}

/** Without this page, which cannot lead to itself. */
export const butItself = <One extends { id: string }>(all: readonly One[], key: string | undefined): One[] => all.filter(({ id }) => id !== `[[${key}]]`);

export const partsOfHeld = (held: Held): string[] => (held === null || (typeof held === "object" && !Array.isArray(held)) ? [] : [held].flat());

/** The same with this one more, or without it. One alone is stored as a plain value. */
export function toggled(held: Held, one: string): Held {
  const all = partsOfHeld(held);
  const now = all.includes(one) ? all.filter((other) => other !== one) : [...all, one];
  return now.length > 1 ? now : (now[0] ?? null);
}
