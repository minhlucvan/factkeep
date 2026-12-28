const inside = globalThis.inside;
const { mustBeText, mustBeList } = inside;

const joined = (text) => text.split(/\s+/u).filter(Boolean).join(" ");

export const fold = (text) => inside.fold(mustBeText(text, "fold"));
export const tidy = (text) => joined(mustBeText(text, "tidy"));
export const words = (text) => mustBeText(text, "words").match(/[\p{L}\p{M}\p{N}]+/gu) ?? [];
export const hash = (text) => inside.hash(mustBeText(text, "hash"));

export function lines(text) {
  const all = mustBeText(text, "lines").split(/\r\n|\n|\r/);
  if (all.at(-1) === "") all.pop();
  return all;
}

export function like(one, other) {
  const [first, second] = [one, other].map((text) => inside.fold(joined(mustBeText(text, "like"))));
  return first === second;
}

export function nearest(word, known) {
  const all = mustBeList(known, "nearest").map((one) => mustBeText(one, "nearest"));
  return inside.nearest(mustBeText(word, "nearest"), all) ?? null;
}

export function find(text, words) {
  const at = mustBeText(text, "find").indexOf(mustBeText(words, "find"));
  if (words === "") throw new Error("find: the words to look for are empty");
  return at < 0 ? null : { value: words, quote: words, at };
}
