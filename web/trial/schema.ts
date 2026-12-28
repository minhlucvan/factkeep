import { Mark, Node, type AnyExtension } from "@tiptap/core";

/** What the server gives and takes. The names are those of `crates/review/src/editor.rs`. */
const attrs = (named: Record<string, unknown>) => () =>
  Object.fromEntries(Object.entries(named).map(([name, value]) => [name, { default: value, rendered: false }]));

const block = (name: string, tag: string, content: string, more: object = {}) =>
  Node.create({ name, group: "block", content, renderHTML: () => [tag, 0], ...more });

const mark = (name: string, tag: string) => Mark.create({ name, renderHTML: () => [tag, 0] });

/** A part that stands there as it is written. */
const asWritten = (name: string, more: object) =>
  Node.create({
    name,
    atom: true,
    addAttributes: attrs({ text: "" }),
    renderText: ({ node }) => String(node.attrs["text"]),
    ...more,
  });

const cell = (name: string, tag: string) =>
  Node.create({
    name,
    content: "paragraph+",
    isolating: true,
    addAttributes: attrs({ side: null }),
    renderHTML: () => [tag, 0],
  });

export const SCHEMA: AnyExtension[] = [
  Node.create({ name: "doc", topNode: true, content: "front? block*" }),
  // The first one is what the editor makes when it needs an empty part.
  block("paragraph", "p", "inline*", { priority: 1000 }),
  Node.create({ name: "text", group: "inline" }),
  asWritten("front", { renderHTML: ({ node }: { node: { attrs: { text: string } } }) => ["pre", { class: "as-is" }, node.attrs.text] }),
  asWritten("asIs", {
    group: "block",
    renderHTML: ({ node }: { node: { attrs: { text: string } } }) => ["pre", { class: "as-is" }, node.attrs.text],
  }),
  asWritten("asIsWords", {
    group: "inline",
    inline: true,
    renderHTML: ({ node }: { node: { attrs: { text: string } } }) => ["span", { class: "as-is" }, node.attrs.text],
  }),
  block("heading", "h2", "inline*", {
    defining: true,
    addAttributes: attrs({ level: 2 }),
    renderHTML: ({ node }: { node: { attrs: { level: number } } }) => [`h${node.attrs.level}`, 0],
  }),
  block("blockquote", "blockquote", "block*", { defining: true }),
  block("callout", "div", "boxTitle? block*", { defining: true, addAttributes: attrs({ word: "note", tone: null, fold: null, next: null }) }),
  block("toggle", "div", "boxTitle block*", { defining: true, addAttributes: attrs({ word: "note", tone: null, fold: null, next: null }) }),
  Node.create({ name: "boxTitle", content: "inline*", defining: true, renderHTML: () => ["div", 0] }),
  block("horizontalRule", "hr", "", { renderHTML: () => ["hr"] }),
  block("codeBlock", "pre", "text*", {
    marks: "",
    code: true,
    defining: true,
    addAttributes: attrs({ language: "" }),
    renderHTML: () => ["pre", ["code", 0]],
  }),
  block("bulletList", "ul", "listItem+"),
  block("orderedList", "ol", "listItem+", {
    addAttributes: attrs({ start: 1 }),
    renderHTML: ({ node }: { node: { attrs: { start: number } } }) => ["ol", { start: node.attrs.start }, 0],
  }),
  Node.create({
    name: "listItem",
    content: "block+",
    defining: true,
    addAttributes: attrs({ done: null }),
    renderHTML: () => ["li", 0],
  }),
  block("table", "table", "tableRow+", { isolating: true, renderHTML: () => ["table", ["tbody", 0]] }),
  Node.create({ name: "tableRow", content: "(tableHeader | tableCell)*", renderHTML: () => ["tr", 0] }),
  cell("tableHeader", "th"),
  cell("tableCell", "td"),
  Node.create({ name: "hardBreak", group: "inline", inline: true, selectable: false, renderHTML: () => ["br"], renderText: () => "\n" }),
  // A line that somebody wrapped by hand. A person sees a space.
  Node.create({ name: "wrap", group: "inline", inline: true, selectable: false, renderHTML: () => ["span", " "], renderText: () => " " }),
  mark("bold", "strong"),
  mark("italic", "em"),
  mark("strike", "s"),
  mark("code", "code"),
  Mark.create({
    name: "link",
    inclusive: false,
    addAttributes: attrs({ href: "", title: "" }),
    renderHTML: ({ mark }) => ["a", { title: String(mark.attrs["href"]) }, 0],
  }),
];
