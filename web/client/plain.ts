/** Characters that turn the reading direction around can make `txt.exe` look like `exe.txt`, and some have no shape at all.
 * The two that join letters are not among them, because some languages and emoji need them. The one that gives an emoji
 * its colour is fine right after an emoji. */
const TURNS =
  /[\u00AD\u034F\u061C\u115F\u1160\u17B4\u17B5\u180B-\u180F\u200B\u200E\u200F\u202A-\u202E\u2060-\u206F\u2800\u3164\uFE00-\uFE0E\uFEFF\uFFA0\u{E0000}-\u{E0FFF}]|(?<!\p{Extended_Pictographic})\uFE0F(?!\u20E3)/gu;

/** The same text with a mark in the place of each of these. */
export const plain = (text: string): string => text.replace(TURNS, (found) => "\uFFFD".repeat(found.length));

/** Where these are in a text that is not changed, because it goes back as it came. */
export const hiddenIn = (text: string): { from: number; to: number }[] => [...text.matchAll(TURNS)].map(({ index, 0: found }) => ({ from: index, to: index + found.length }));

/** Whether a text is an HTML comment and nothing more. Nobody sees one in another program, but every agent reads it. */
export const isNote = (text: string): boolean => /^(\s*<!--(?:(?!-->)[^])*-->)+\s*$/.test(text);

/** The same for every text in an answer. Whoever sends a value back takes the one that `Records` keeps, not this one. */
export function plainly(value: unknown): unknown {
  if (typeof value === "string") return plain(value);
  if (Array.isArray(value)) return value.map(plainly);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).map(([name, inner]) => [plain(name), plainly(inner)]));
}
