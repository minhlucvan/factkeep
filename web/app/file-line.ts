import type { Doc } from "../client/shapes.ts";

/** Endings of files that people know. A page called "Version 1.2" is none. */
const FILE = /\.(pdf|docx?|xls[xm]?|pptx?|odt|ods|odp|csv|txt|png|jpe?g|gif|webp|svg|heic|zip|mp[34]|mov|wav|html?|json|xml|eml)( \(\d+\))?$/i;
const LINK = /^\[\[[^[\]|\n]+\|([^[\]\n]+)\]\]$/;

/** Whether a line is only a link to a file. It looks like a file then, and not like words. */
export function isFileLine({ type, content }: Doc): boolean {
  const [one, ...more] = content ?? [];
  if (type !== "paragraph" || !one || more.length) return false;
  const written = one.type === "mention" ? String(one.attrs?.["text"]) : (one.text ?? "");
  return FILE.test(LINK.exec(written)?.[1] ?? "");
}

const WHOLE = /^\[\[[^[\]\n]+\]\]$/;
const LISTS = ["bulletList", "orderedList", "listItem"];

/** The links that have a line of the text for themselves, as they are written. A line of a list is one too. */
export const linkLines = (parts: readonly Doc[]): string[] => parts.flatMap(linksOf);

function linksOf({ type, content = [] }: Doc): string[] {
  if (LISTS.includes(type)) return linkLines(content);
  const [one, ...more] = content;
  if (type !== "paragraph" || !one || more.length) return [];
  if (one.type === "mention") return [String(one.attrs?.["text"])];
  const href = one.marks?.find((mark) => mark.type === "link")?.attrs?.["href"];
  return href !== undefined ? [String(href)] : WHOLE.test(one.text ?? "") ? [one.text!] : [];
}
