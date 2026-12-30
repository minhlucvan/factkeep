import { getSchema, Mark, Node, type AnyExtension } from "@tiptap/core";
import { Fragment, type Node as Part, type Schema } from "@tiptap/pm/model";

import { plain } from "../../../client/plain.ts";
import { calledBox } from "../../words.ts";
import type { Boxed } from "./boxes.ts";

/** What the server gives and takes. The names are those of `crates/review/src/editor.rs`. */
const attrs = (named: Record<string, unknown>) => () =>
  Object.fromEntries(Object.entries(named).map(([name, value]) => [name, { default: value, rendered: false }]));

type Own = { node: Part };

const block = (name: string, tag: string, content: string, more: object = {}) => Node.create({ name, group: "block", content, renderHTML: () => [tag, 0], ...more });
const mark = (name: string, tag: string) => Mark.create({ name, renderHTML: () => [tag, 0] });

/** A part that stands there as it is written. Nobody changes it here. */
const asWritten = (name: string, tag: string, more: object = {}) =>
  Node.create({
    name,
    atom: true,
    addAttributes: attrs({ text: "" }),
    renderText: ({ node }) => String(node.attrs["text"]),
    // Some signs have no shape, or turn what stands behind them around. The page keeps them, and a person sees a mark.
    renderHTML: ({ node }: Own) => [tag, { class: "as-is" }, plain(String(node.attrs["text"]))],
    ...more,
  });

const BOXED: Record<keyof Boxed, null | string> = { word: "note", tone: null, fold: null, next: null };
const groundOf = ({ attrs }: Part): Record<string, string> => (attrs["tone"] === null ? {} : { "data-tone": String(attrs["tone"]) });
/** The attributes of a part that opens. Its button is drawn in `looks.ts`. */
export const ofToggle = (node: Part): Record<string, string> => ({ "data-type": "details", ...groundOf(node) });

const SIDES = ["left", "center", "right"];
const cell = (name: string, tag: string) =>
  Node.create({
    name,
    content: "paragraph+",
    isolating: true,
    addAttributes: attrs({ side: null }),
    renderHTML: ({ node }: Own) => [tag, SIDES.includes(node.attrs["side"]) ? { class: `to-${node.attrs["side"]}` } : {}, 0],
  });

/** Only these lead out of the app. Any other address is no link that a browser may follow. */
export const OUTSIDE = /^(https?:\/\/|mailto:)/i;

export const PARTS: AnyExtension[] = [
  Node.create({ name: "doc", topNode: true, content: "front? titleLine? (block | part)*" }),
  // The first one is what the editor makes when it needs an empty part.
  block("paragraph", "p", "inline*", { priority: 1000 }),
  Node.create({ name: "text", group: "inline" }),
  // The properties stand above the text, so here they are only kept.
  asWritten("front", "pre", { renderHTML: () => ["pre", { hidden: "" }] }),
  // The heading that says the title again. See `title.ts`.
  Node.create({ name: "titleLine", atom: true, selectable: false, addAttributes: attrs({ line: null }), renderText: () => "", renderHTML: () => ["div", { hidden: "" }] }),
  asWritten("asIs", "pre", { group: "block" }),
  asWritten("asIsWords", "span", { group: "inline", inline: true }),
  block("heading", "h2", "inline*", {
    defining: true,
    // With `tab` it begins a tab of the page, and stands in the row of the tabs. See `tabs.ts`.
    addAttributes: attrs({ level: 2, tab: null }),
    // The elements are those of the design. The title of the page is above all of them, and a screen reader hears that.
    renderHTML: ({ node }: Own) => [`h${Math.min(Number(node.attrs["level"]), 3)}`, { "aria-level": Math.min(Number(node.attrs["level"]) + 1, 6) }, 0],
  }),
  block("blockquote", "blockquote", "block*", { defining: true }),
  // Grey is its ground by itself. With a tone its corners would be those of a paragraph with a colour.
  block("callout", "div", "boxTitle? block*", {
    defining: true,
    addAttributes: attrs(BOXED),
    renderHTML: ({ node }: Own) => ["div", { class: "callout", "data-callout": "", ...(node.attrs["tone"] !== "grey" && groundOf(node)), role: "note", "aria-label": calledBox(String(node.attrs["word"])) }, 0],
  }),
  // Its first line is always seen, and the others only while it is open. See `opened.ts`.
  block("toggle", "div", "boxTitle block*", { defining: true, addAttributes: attrs(BOXED), renderHTML: ({ node }: Own) => ["div", ofToggle(node), ["div", 0]] }),
  Node.create({ name: "boxTitle", content: "inline*", defining: true, renderHTML: () => ["summary", 0] }),
  // A table, tasks or pages of a place, or a view. It stands by itself in the page, so it is no `block`. See `../../folder/part.tsx`.
  Node.create({
    name: "part",
    atom: true,
    addAttributes: attrs({ show: "table", to: "#", title: "", kind: null, view: null, whole: false, set: null }),
    renderText: ({ node }) => String(node.attrs["title"]),
    renderHTML: ({ node }: Own) => ["div", { "data-part": String(node.attrs["show"]) }, plain(String(node.attrs["title"]))],
  }),
  block("horizontalRule", "hr", "", { renderHTML: () => ["hr"] }),
  block("codeBlock", "pre", "text*", { marks: "", code: true, defining: true, addAttributes: attrs({ language: "" }), renderHTML: () => ["pre", ["code", 0]] }),
  block("bulletList", "ul", "listItem+"),
  block("orderedList", "ol", "listItem+", { addAttributes: attrs({ start: 1 }), renderHTML: ({ node }: Own) => ["ol", { start: node.attrs["start"] }, 0] }),
  Node.create({ name: "listItem", content: "block+", defining: true, addAttributes: attrs({ done: null }), renderHTML: () => ["li", 0] }),
  block("table", "table", "tableRow+", { isolating: true, renderHTML: () => ["div", { class: "tableWrapper" }, ["table", ["tbody", 0]]] }),
  Node.create({ name: "tableRow", content: "(tableHeader | tableCell)*", renderHTML: () => ["tr", 0] }),
  cell("tableHeader", "th"),
  cell("tableCell", "td"),
  Node.create({ name: "hardBreak", group: "inline", inline: true, selectable: false, renderHTML: () => ["br"], renderText: () => "\n" }),
  // A line that somebody wrapped by hand. A person sees a space.
  Node.create({ name: "wrap", group: "inline", inline: true, selectable: false, renderHTML: () => ["span", " "], renderText: () => " " }),
  // A link to another page. The server has it as the words `[[Name|words]]`, and `links.ts` turns the one into the other.
  Node.create({
    name: "mention",
    group: "inline",
    inline: true,
    atom: true,
    selectable: false,
    addAttributes: attrs({ text: "" }),
    renderText: ({ node }) => calledIn(String(node.attrs["text"])),
    renderHTML: ({ node }: Own) => ["span", { class: "men", "data-type": "mention" }, plain(calledIn(String(node.attrs["text"])))],
  }),
  mark("bold", "strong"),
  mark("italic", "em"),
  mark("strike", "s"),
  mark("code", "code"),
  Mark.create({
    name: "link",
    inclusive: false,
    addAttributes: attrs({ href: "", title: "" }),
    renderHTML: ({ mark }) => ["a", { title: String(mark.attrs["href"]), ...(OUTSIDE.test(String(mark.attrs["href"])) && { href: String(mark.attrs["href"]) }) }, 0],
  }),
  // A value of another page as it is now. If nobody writes in it, the page keeps the words that it has.
  Mark.create({
    name: "value",
    inclusive: false,
    addAttributes: attrs({ cite: null, shown: "", stored: "" }),
    renderHTML: ({ mark }) => ["span", { class: "fact", "data-cite": String(mark.attrs["cite"]), title: `The page says ${String(mark.attrs["stored"])}` }, 0],
  }),
];

export const schema: Schema = getSchema(PARTS);

/** The same words without the marks of values. A value has its source only at its place in its page. Anywhere else the
 * server would write the old words, which nobody saw. */
export const seenIn = (parts: Fragment): Fragment =>
  Fragment.from(parts.content.map((part) => (part.isText ? part.mark(part.marks.filter(({ type }) => type.name !== "value")) : part.copy(seenIn(part.content)))));

/** Whether a value is among these that nobody can tell any more. The server shows it as it is stored. */
export function isLostIn(parts: Fragment): boolean {
  let isLost = false;
  parts.descendants(({ marks }) => {
    isLost ||= marks.some(({ type, attrs }) => type.name === "value" && attrs["shown"] === attrs["stored"]);
  });
  return isLost;
}

/** What stands before the text and is not shown in it: the properties, and the title. */
export const isUnseen = ({ type }: Part): boolean => type.name === "front" || type.name === "titleLine";
/** How many of these there are. */
export const unseenIn = (doc: Part): number => [0, 1].filter((at) => at < doc.childCount && isUnseen(doc.child(at))).length;

/** The words of a link that is written as `[[Name|words]]`. */
export function calledIn(written: string): string {
  const [name = "", ...words] = written.slice(2, -2).split("|");
  return words.join("|").trim() || name.trim().replace(/^#/, "").replaceAll("#", " › ");
}

/** What a person reads for something in a line that is no text. */
export function leafWords(node: Part): string {
  if (node.type.name === "hardBreak") return "\n";
  if (node.type.name === "wrap") return " ";
  if (node.type.name === "mention") return calledIn(String(node.attrs["text"]));
  return String(node.attrs[node.type.name === "part" ? "title" : "text"] ?? "");
}
/** All words of a part, with a new line between two parts. */
export const wordsOf = (node: Part): string => (node.isLeaf ? leafWords(node) : node.textBetween(0, node.content.size, "\n", leafWords));
