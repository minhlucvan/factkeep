import type { SignName } from "../design/signs.tsx";

/** What a part with words can be. */
export const KINDS = ["text", "h1", "h2", "h3", "bullets", "numbers", "todo", "toggle", "quote", "callout", "code"] as const;
export type Kind = (typeof KINDS)[number];
/** What can be put into a page. */
export type BlockName = Kind | "line" | "table";
/** `also` are other words that a person may look for. */
export type Block = { id: BlockName; sign: SignName; name: string; says?: string; also?: string };

export const BLOCKS: readonly Block[] = [
  { id: "text", sign: "text", name: "Text", says: "Plain words", also: "paragraph" },
  { id: "h1", sign: "h1", name: "Heading 1", says: "Large", also: "title" },
  { id: "h2", sign: "h2", name: "Heading 2", says: "Middle", also: "title" },
  { id: "h3", sign: "h3", name: "Heading 3", says: "Small", also: "title" },
  { id: "bullets", sign: "bullet", name: "Bullet list", also: "points" },
  { id: "numbers", sign: "ordered", name: "Numbered list", also: "ordered steps" },
  { id: "todo", sign: "tick", name: "To-do list", also: "checkbox tick task" },
  { id: "toggle", sign: "toggle", name: "Toggle", says: "Hides what is inside", also: "details open close" },
  { id: "quote", sign: "quote", name: "Quote", also: "citation" },
  { id: "callout", sign: "call", name: "Callout", says: "A box that stands out", also: "note tip warning" },
  { id: "code", sign: "code", name: "Code", also: "program" },
  { id: "line", sign: "line", name: "Line", says: "Separates two parts", also: "divider rule" },
  { id: "table", sign: "table", name: "Table", says: "A simple one, for words", also: "grid rows columns" },
];
