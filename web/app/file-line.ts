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
