import type { JSONContent } from "@tiptap/core";

/** The links of a page as they are written, by the server. Nothing if it cannot say yet which words are one. */
export type Links = Readonly<Record<string, unknown>>;

/** `![[Name]]` puts something into the page, and is no link. The server looks for the same, in `links.rs`. */
const WRITTEN = /(?<!!)(\[\[[^[\]\n]+\]\])/;

/** The document of the server with a part of its own for each link that is written as `[[Name]]`. Whoever wrote
 * `\[\[Name]]` wanted no link, and only `links` knows that. */
export function asLinks(node: JSONContent, links: Links | undefined): JSONContent {
  if (node.type === "codeBlock" || !node.content) return node;
  return { ...node, content: node.content.flatMap((one) => (one.type === "text" ? inWords(one, links) : [asLinks(one, links)])) };
}

function inWords(one: JSONContent, links: Links | undefined): JSONContent[] {
  if (one.marks?.some(({ type }) => type === "code" || type === "link")) return [one];
  const all: JSONContent[] = [];
  const { text = "", type: _, ...looks } = one;
  for (const [at, piece] of text.split(WRITTEN).entries()) {
    if (!piece) continue;
    if (at % 2 && (!links || Object.hasOwn(links, piece))) all.push({ type: "mention", attrs: { text: piece }, ...looks });
    else all.push({ type: "text", text: piece, ...looks });
  }
  return all;
}

/** A part as the server takes it. */
export function asWords(node: JSONContent): JSONContent {
  if (!node.content) return node;
  const content: JSONContent[] = [];
  for (const one of node.content) {
    const { attrs, ...rest } = one;
    const words = one.type === "mention" ? { ...rest, type: "text", text: String(attrs?.["text"]) } : asWords(one);
    const last = content.at(-1);
    // The server gives them as one, too.
    if (words.type === "text" && last?.type === "text" && JSON.stringify(words.marks ?? []) === JSON.stringify(last.marks ?? [])) content[content.length - 1] = { ...last, text: `${last.text}${words.text}` };
    else content.push(words);
  }
  return { ...node, content };
}

/** How a link to this page is written. Signs that would end it early are left out of its words. */
export function linkTo(key: string, title: string): string {
  const words = title.replace(/[[\]|\s]+/g, " ").trim();
  return words && words !== key ? `[[${key}|${words}]]` : `[[${key}]]`;
}
