import type { Doc, PlaceIn, Thread } from "../../client/shapes.ts";
import { isAgent, large, lastPart } from "../words.ts";

export const threadsOf = (page: string, isResolved = false): string => `/v1/page/threads?${new URLSearchParams({ page, ...(isResolved && { resolved: "true" }) })}`;

/** A name in the words begins behind a space or a bracket, so an address of mail names nobody. */
const NAMES = /(?<![\p{L}\p{N}_@.-])@([\p{L}\p{N}_-]+)/gu;

/** How somebody is called behind an `@`: in one word. */
export const wordFor = (key: string): string => (isAgent(key) ? lastPart(key) : lastPart(key).split("-").map(large).join("-"));

const isCalled = (key: string, word: string): boolean => lastPart(key).toLowerCase() === word.toLowerCase();

/** Whom the words name, of those that one can name. `chosen` has who was taken from the menu, by the word that stands for
 * them: a person and an agent can have the same name. Without that it is the person, who was not asked to do anything. */
export function mentionsIn(words: string, who: readonly string[], chosen: ReadonlyMap<string, string> = new Map()): string[] {
  const people = [...who].sort((one, other) => Number(isAgent(one)) - Number(isAgent(other)));
  return [...new Set([...words.matchAll(NAMES)].flatMap(([, word = ""]) => chosen.get(word.toLowerCase()) ?? people.find((key) => isCalled(key, word)) ?? []))];
}

/** The words in pieces, so that each name has a look of its own. */
export function apartIn(words: string, mentions: readonly string[]): { text: string; isName?: true }[] {
  const pieces: { text: string; isName?: true }[] = [];
  let last = 0;
  for (const found of words.matchAll(NAMES)) {
    if (!mentions.some((key) => isCalled(key, found[1]!))) continue;
    if (found.index > last) pieces.push({ text: words.slice(last, found.index) });
    last = found.index + found[0].length;
    pieces.push({ text: found[0], isName: true });
  }
  if (last < words.length) pieces.push({ text: words.slice(last) });
  return pieces;
}

export type Passage = { quote: string; before?: string };
export const passageIn = (at: PlaceIn | undefined): Passage | undefined => (at && "passage" in at ? at.passage : undefined);

/** Where these words stand in one part of a text, whose words come in pieces: in which piece, and how far in it. */
export function rangesOf(texts: readonly string[], { quote, before }: Passage): { from: [number, number]; to: [number, number] } | undefined {
  const all = texts.join("");
  const places: number[] = [];
  for (let at = all.indexOf(quote); quote && at >= 0; at = all.indexOf(quote, at + 1)) places.push(at);
  const start = places.find((at) => at > 0 && !!before && (all.slice(0, at).endsWith(before) || before.endsWith(all.slice(0, at)))) ?? places[0];
  if (start === undefined) return undefined;
  const spot = (at: number, isEnd: boolean): [number, number] => {
    let left = at;
    for (const [piece, { length }] of texts.entries()) {
      if (left < length || (isEnd && left === length)) return [piece, left];
      left -= length;
    }
    return [texts.length - 1, texts.at(-1)!.length];
  };
  return { from: spot(start, false), to: spot(start + quote.length, true) };
}

/** The words of each part that holds words itself, such as one paragraph or one cell. */
function linesOf(parts: readonly Doc[]): string[] {
  return parts.flatMap((part) => {
    const inside = part.content ?? [];
    return inside.some(({ type }) => type === "text") ? [inside.map(({ text = "" }) => text).join("")] : linesOf(inside);
  });
}

/** Those about the page stand below its title, and those about words stand at them. If the words are gone, or are no words
 * but a cell, the thread is still about the page. */
export function sorted(threads: readonly Thread[], parts: readonly Doc[]): { page: Thread[]; words: Thread[] } {
  const lines = linesOf(parts);
  const isAtWords = ({ at }: Thread): boolean => {
    const passage = passageIn(at);
    return passage !== undefined && lines.some((line) => line.includes(passage.quote));
  };
  return { page: threads.filter((one) => !isAtWords(one)), words: threads.filter(isAtWords) };
}
