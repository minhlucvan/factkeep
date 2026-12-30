import type { Role, Thread, ThreadSaid } from "../../client/shapes.ts";
import { isAgent } from "../words.ts";

/** What tells an agent that these words are to be other ones, and the app which thread this is. */
const ASKS = "Suggest other words for this part of the page. Answer only with the new words, in Markdown, and change nothing in the page. Its links and looks stand in the page itself.";
const BETWEEN = `\n\n${ASKS}\n\n`;
/** So many letters fit into one question, with all that stands around them. */
export const MOST_ASKED = 6_000;

const plain = (words: string): string => words.replace(/[^\S\n]+$/gm, "").trim();
/** Whether both say the same. What is at the end of a line does not count, because it can get lost on the way. */
export const isSame = (one: string, other: string): boolean => plain(one) === plain(other);

/** The words of a thread that asks for other words. `about` are those of the parts as they are now. */
export const askFor = (wish: string, about: string): string => `${wish.trim()}${BETWEEN}${plain(about).replace(/^/gm, "> ")}`;

/** Other words for parts of a page: what was asked, which words these parts had then, and the last answer of an agent. */
export type Suggestion = { thread: string; wish: string; words: string; answer?: ThreadSaid };

export function suggestionOf({ thread, said }: Thread): Suggestion | undefined {
  const text = said[0]?.text ?? "";
  const at = text.indexOf(BETWEEN);
  if (at < 0) return undefined;
  const answer = said.findLast((line) => line.is_answer && line.doc);
  return { thread, wish: text.slice(0, at), words: text.slice(at + BETWEEN.length).replace(/^> ?/gm, ""), ...(answer && { answer }) };
}

/** More words than this are not compared, and nothing is marked. */
const MOST_COMPARED = 1_500;
/** A word with what stands inside of it, such as `11.40`, or one other sign. */
const WORD = /[\p{L}\p{N}]+(?:[.,'’-][\p{L}\p{N}]+)*|[^\s\p{L}\p{N}]/gu;
type Place = [from: number, to: number];
/** Where words stand in `now` that are not in `was`, the ones beside each other as one. */
export function newWords(was: string, now: string): Place[] {
  const old = was.match(WORD) ?? [];
  const all = [...now.matchAll(WORD)].map(({ 0: word, index }) => ({ word, from: index, to: index + word.length }));
  if (old.length > MOST_COMPARED || all.length > MOST_COMPARED) return [];
  // How many words both have in common from here on.
  const wide = all.length + 1;
  const common = new Uint16Array((old.length + 1) * wide);
  for (let one = old.length - 1; one >= 0; one--) {
    for (let two = all.length - 1; two >= 0; two--) common[one * wide + two] = old[one] === all[two]!.word ? common[(one + 1) * wide + two + 1]! + 1 : Math.max(common[(one + 1) * wide + two]!, common[one * wide + two + 1]!);
  }
  const found: Place[] = [];
  let isBeside = false;
  for (let one = 0, two = 0; two < all.length; ) {
    if (one < old.length && old[one] === all[two]!.word) {
      one += 1;
      two += 1;
      isBeside = false;
    } else if (one < old.length && common[(one + 1) * wide + two]! >= common[one * wide + two + 1]!) one += 1;
    else {
      const { from, to } = all[two++]!;
      if (isBeside) found.at(-1)![1] = to;
      else found.push([from, to]);
      isBeside = true;
    }
  }
  return found;
}

/** Whether this person can ask for other words, and take them. A comment on a plan changes the plan, so there it is not. */
export const mayAsk = ({ role, me, writes, isTrashed, isLocked, isPlanChanged }: { role: Role; me: string; writes: boolean; isTrashed: boolean; isLocked: boolean; isPlanChanged: boolean }): boolean =>
  role !== "read" && !isAgent(me) && writes && !isTrashed && !isLocked && !isPlanChanged;
