import type { JSONContent } from "@tiptap/core";

const simple = (words: string): string => words.replace(/\s+/g, " ").trim();

/** Many texts begin with the title of their page, which stands above the text already. Such a heading becomes a part that
 * nobody sees. One that says more, with a link or a value, is shown: it says that nowhere else. */
export function withTitle(doc: JSONContent, title: string): JSONContent {
  const parts = doc.content ?? [];
  const at = parts[0]?.type === "front" ? 1 : 0;
  const line = parts[at];
  const words = line?.content ?? [];
  const isOnly = line?.type === "heading" && words.length > 0 && words.every(({ type, marks }) => type === "text" && !marks?.some((mark) => mark.type === "link" || mark.type === "value"));
  if (!isOnly || simple(words.map(({ text }) => text).join("")) !== simple(title)) return doc;
  return { ...doc, content: parts.toSpliced(at, 1, { type: "titleLine", attrs: { line } }) };
}

/** The same part as the server takes it. */
export const asLine = (part: JSONContent): JSONContent => (part.type === "titleLine" ? (part.attrs!["line"] as JSONContent) : part);

/** The heading with another title. */
export const lineOf = (line: JSONContent, title: string): JSONContent => ({ ...line, content: [{ type: "text", text: title }] });
