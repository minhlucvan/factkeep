import type { Block, Mark, Part } from "../../client/shapes.ts";
import { placeName } from "../words.ts";

/** Some words that all changed or all stayed, with their own looks, and where a link that ends here leads. */
export type Piece = { from: number; text: string; marks: Mark[]; isIn: boolean; leads: string[] };

/** Cuts a text where a part of it begins or ends, and where a link ends. */
export function piecesOf(text: string, marks: readonly Mark[], parts: readonly Part[]): Piece[] {
  const links = marks.flatMap((mark) => (mark[2] === "link" ? [{ from: mark[0], to: mark[1], address: mark[3] }] : []));
  const cuts = [...new Set([0, text.length, ...parts.flat(), ...links.map(({ to }) => to)])].sort((one, two) => one - two);
  return cuts.slice(0, -1).map((from, at) => {
    const to = cuts[at + 1] as number;
    const inside = marks.filter(([start, end]) => start < to && end > from);
    return {
      from,
      text: text.slice(from, to),
      marks: inside.map(([start, end, ...look]) => [Math.max(start, from) - from, Math.min(end, to) - from, ...look] as Mark),
      isIn: parts.some(([start, end]) => start <= from && end >= to),
      // Someone who says yes to a link says yes to where it leads. One that stands there in full is not said twice.
      leads: links.filter((link) => link.to === to && link.address.trim() !== text.slice(link.from, link.to).trim()).map(({ address }) => address),
    };
  });
}

const WRITTEN = /(?<!!)\[\[([^[\]|\n]+)(?:\|([^[\]\n]+))?\]\]/g;
/** The words with each link that is written as `[[key|words]]` told by the title of its page. If its own words say
 * something else, the title stands behind them: a yes covers where it leads. */
export const withTitles = (words: string, titles: Readonly<Record<string, string>>): string =>
  words.replace(WRITTEN, (_, key: string, own?: string) => {
    const title = Object.hasOwn(titles, key) ? titles[key]! : placeName(key);
    return !own || own.trim() === title ? title : `${own.trim()} (${title})`;
  });

export const leadsTo = (marks: readonly Mark[]): ReadonlySet<string> => new Set(marks.flatMap((mark) => (mark[2] === "link" ? [mark[3]] : [])));

/** What a person calls a block. */
export const CALLED: Record<Block["shape"], string> = {
  heading: "heading",
  paragraph: "paragraph",
  item: "line of a list",
  quote: "quotation",
  code: "code",
  rule: "line across",
  table: "table",
  chart: "chart",
};

/** Whether the words and their looks are the same as before, so that only their place in the page is another. */
export const isMoved = ({ text, marks, was }: Block): boolean => was !== undefined && was.text === text && JSON.stringify(was.marks) === JSON.stringify(marks);
