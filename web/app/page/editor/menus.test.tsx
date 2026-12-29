import type { Command } from "@tiptap/pm/state";
import { EditorState, TextSelection } from "@tiptap/pm/state";
import { DOMSerializer } from "@tiptap/pm/model";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { addressFrom, BLOCKS, carry, choose, chooseOnly, link, linkOf, remove, tick } from "./acts.ts";
import { turns } from "./bubble.tsx";
import { gapAt, linesFor, partAt, tones } from "./grip.tsx";
import { looks } from "./looks.ts";
import { Choices, goal, Offers, optionId, spotFor } from "./menu.tsx";
import { schema, wordsOf } from "./schema.ts";

type Json = { type: string; attrs?: object; content?: Json[]; text?: string; marks?: Json[] };
const words = (text: string, href?: string, ...looks: string[]): Json => ({ type: "text", text, marks: [...(href ? [{ type: "link", attrs: { href } }] : []), ...looks.map((type) => ({ type }))] });
const p = (...content: Json[]): Json => ({ type: "paragraph", content });
const todo = (done: boolean | null, text: string): Json => ({ type: "bulletList", content: [{ type: "listItem", attrs: { done }, content: [p(words(text))] }] });
const open = (content: Json[], from = 1, to = from) => {
  const doc = schema.nodeFromJSON({ type: "doc", content });
  doc.check();
  return EditorState.create({ doc, selection: TextSelection.create(doc, from, to) });
};
function after(state: EditorState, act: Command): EditorState {
  let now = state;
  act(state, (tr) => (now = state.apply(tr)));
  now.doc.check();
  return now;
}
const all = ({ doc }: EditorState) => doc.content.content.map(wordsOf);
const links = ({ doc }: EditorState) => {
  const found: string[] = [];
  doc.descendants((node) => void (node.isText && found.push(`${node.text}>${linkOfNode(node.marks)}`)));
  return found;
};
const linkOfNode = (marks: readonly { type: { name: string }; attrs: Record<string, unknown> }[]) => String(marks.find(({ type }) => type.name === "link")?.attrs["href"] ?? "");

test("a link that is partly chosen changes as a whole, and its neighbour stays", () => {
  const page = [p(words("see "), words("the ", "https://a.example"), words("site", "https://a.example", "bold"), words("next", "https://b.example"))];
  const partly = open(page, 7, 8);
  expect(linkOf(partly)).toBe("https://a.example");
  expect(links(after(partly, link("https://c.example")))).toEqual(["see >", "the >https://c.example", "site>https://c.example", "next>https://b.example"]);
  expect(links(after(partly, link(null)))).toEqual(["see the >", "site>", "next>https://b.example"]);
  expect(links(after(open(page, 1, 4), link("https://c.example")))[0]).toBe("see>https://c.example");
  // The words end where the link begins. That touches it, and is no part of it.
  expect(links(after(open(page, 1, 5), link("https://c.example")))).toContain("the >https://a.example");
  expect(links(after(open([p(words("ab", "https://a.example"), words("cd"))], 3, 5), link("https://c.example")))).toEqual(["ab>https://a.example", "cd>https://c.example"]);
  expect(link("https://c.example")(open(page, 3))).toBe(false);
});

test("an address leads to the web or to an e-mail, and to nothing else", () => {
  expect(["https://a.example", " a.example/b ", "mailto:ana@a.example", "localhost:8080/x"].map(addressFrom)).toEqual(["https://a.example", "https://a.example/b", "mailto:ana@a.example", "https://localhost:8080/x"]);
  expect(["", "  ", "two words", "javascript:alert(1)", "data:text/html,x", "JavaScript:x", "file:///a"].map(addressFrom)).toEqual([null, null, null, null, null, null, null]);
});

const FRONT: Json = { type: "front", attrs: { text: "---\na: 1\n---\n" } };
test("a part that is dragged goes where the line was, and never above the values", () => {
  const page = open([p(words("a")), p(words("b")), p(words("c"))]);
  expect(all(after(page, carry(0, 3)))).toEqual(["b", "c", "a"]);
  expect(all(after(page, carry(2, 0)))).toEqual(["c", "a", "b"]);
  expect(all(after(page, carry(0, 2)))).toEqual(["b", "a", "c"]);
  expect([carry(1, 1), carry(1, 2), carry(5, 0), carry(0, 4)].map((act) => act(page))).toEqual([false, false, false, false]);
  const held = open([FRONT, p(words("a")), p(words("b"))], 2);
  expect([carry(2, 0)(held), carry(0, 3)(held), carry(2, 1)(held)]).toEqual([false, false, true]);
});

test("the handle means its own part, and not all that is chosen", () => {
  const page = open([p(words("a")), p(words("b")), { type: "horizontalRule" }, p(words("c"))], 1, 5);
  expect(all(after(after(page, chooseOnly(0)), remove))).toEqual(["b", "", "c"]);
  expect(all(after(after(page, chooseOnly(2)), remove))).toEqual(["a", "b", "c"]);
  // What is chosen in the part itself stays chosen.
  expect(chooseOnly(1)(open([p(words("a")), p(words("bcd"))], 5, 6))).toBe(false);
  expect(choose(9)(page)).toBe(false);
});

test("a to-do is ticked by a key, and another part is not", () => {
  const page = open([todo(false, "Close")], 3);
  const done = after(page, tick);
  expect(done.doc.firstChild?.firstChild?.attrs["done"]).toBe(true);
  expect(after(done, tick).doc.eq(page.doc)).toBe(true);
  expect(tick(open([todo(null, "Milk")], 3))).toBe(false);
  expect(tick(open([p(words("a"))]))).toBe(false);
});

test("to-dos and an empty part have the names that the design gives them", () => {
  const told = (state: EditorState, writes = true) => looks(state, writes).map((one) => [one.from, (one as unknown as { type: { attrs: object } }).type.attrs]);
  expect(told(open([todo(true, "a"), todo(null, "b")], 3))).toEqual([[0, { "data-type": "taskList" }]]);
  expect(told(open([p()]))).toEqual([[0, { class: "is-empty", "data-placeholder": "Write, or type / for blocks" }]]);
  expect(told(open([{ type: "heading", attrs: { level: 1 } }]))).toEqual([[0, { class: "is-empty", "data-placeholder": "Heading" }]]);
  // The words from a `/` on are an element, so that the menu knows its place.
  expect(told(open([p(words("ab /he"))], 7))).toEqual([[4, { nodeName: "span", class: "suggestion" }]]);
  // Nobody is asked to write who may not. A cell stays empty, and so does a part without the cursor.
  expect(told(open([p()]), false)).toEqual([]);
  expect(told(open([{ type: "table", content: [{ type: "tableRow", content: [{ type: "tableCell", content: [p()] }] }] }], 4))).toEqual([]);
  expect(told(open([p(), p(words("a"))], 3))).toEqual([]);
});

test("the parts are the elements of the design, and a strange address is no link", () => {
  const spec = (json: Json) => DOMSerializer.fromSchema(schema).nodes[json.type]!(schema.nodeFromJSON(json)) as unknown as [string, object];
  expect([1, 2, 3, 6].map((level) => spec({ type: "heading", attrs: { level } }).slice(0, 2))).toEqual([["h1", { "aria-level": 2 }], ["h2", { "aria-level": 3 }], ["h3", { "aria-level": 4 }], ["h3", { "aria-level": 6 }]]);
  const drawn = (href: string) => (DOMSerializer.fromSchema(schema).marks["link"]!(schema.marks["link"]!.create({ href }), true) as unknown as [string, { href?: string }])[1].href;
  expect(["https://a.example", "mailto:ana@a.example", "javascript:alert(1)", "../b.md"].map(drawn)).toEqual(["https://a.example", "mailto:ana@a.example", undefined, undefined]);
});

test("a menu stands below, above if there is no room, and always in the window", () => {
  const room = { width: 400, height: 300 };
  const box = { width: 100, height: 80 };
  expect(spotFor({ left: 50, top: 20, bottom: 40 }, box, room)).toEqual({ left: 50, top: 44 });
  expect(spotFor({ left: 390, top: 250, bottom: 270 }, box, room)).toEqual({ left: 292, top: 166 });
  expect(spotFor({ left: -20, top: 60, bottom: 250 }, box, room)).toEqual({ left: 8, top: 212 });
});

test("the arrows go round in a menu", () => {
  expect([goal("ArrowDown", 2, 3), goal("ArrowUp", 0, 3), goal("Home", 2, 3), goal("End", 0, 3), goal("a", 0, 3)]).toEqual([0, 2, 0, 2, undefined]);
});

test("a height belongs to a part, and a line shows before which one it goes", () => {
  const rows = [{ top: 0, bottom: 20 }, { top: 30, bottom: 50 }];
  expect([-1, 10, 22, 25, 28, 60].map((y) => partAt(rows, y))).toEqual([0, 0, 0, undefined, 1, undefined]);
  expect([5, 15, 39, 41].map((y) => gapAt(rows, y))).toEqual([0, 1, 1, 2]);
  // What stands in other tabs has no height. Nothing is put there.
  const tabbed = [{ top: 0, bottom: 0 }, ...rows, { top: 0, bottom: 0 }];
  expect([5, 41].map((y) => gapAt(tabbed, y, 1, 3))).toEqual([1, 3]);
});

test("the menu of a part offers only what can be done", () => {
  const names = (...given: Parameters<typeof linesFor>) => linesFor(...given).map((line) => (line === "between" ? "-" : line.name));
  expect(names(3, 1, 0, true)).toEqual(["Turn into", "Duplicate", "Move up", "Move down", "-", "Delete"]);
  expect(names(3, 1, 1, false)).toEqual(["Duplicate", "Move down", "-", "Delete"]);
  expect(names(1, 0, 0, true)).toEqual(["Turn into", "Duplicate", "-", "Delete"]);
  expect(names(1, 0, 0, true, "teal")).toEqual(["Turn into", "Colour", "Duplicate", "-", "Delete"]);
  const colors = tones("teal").filter((line) => line !== "between");
  expect(colors.map(({ name }) => name)).toEqual(["None", "Grey", "Red", "Orange", "Yellow", "Green", "Teal", "Blue", "Pink"]);
  expect(colors.filter(({ isChosen }) => isChosen).map(({ name }) => name)).toEqual(["Teal"]);
  expect(turns.map(({ name }) => name)).toEqual(["Text", "Heading 1", "Heading 2", "Heading 3", "Bullet list", "Numbered list", "To-do list", "Toggle", "Quote", "Callout", "Code"]);
});

test("the menus have the elements of the design, and say what they are", () => {
  const spot = { left: 0, top: 0, bottom: 0 };
  const offers = renderToStaticMarkup(<Offers name="Blocks" id="x" lines={BLOCKS.slice(0, 2)} at={1} spot={spot} onChoose={() => {}} />);
  expect(offers).toMatch(/^<div id="sug" class="menu" role="listbox" aria-label="Blocks">/);
  expect(offers).toContain(`id="${optionId("x", "h1")}" role="option" aria-selected="true" tabindex="-1"><svg class="i" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6v12M12 6v12M4 12h8M17 10l3-2v10"></path></svg><span>Heading 1<small>Large</small></span></button>`);
  expect(offers.match(/aria-selected="true"/g)).toHaveLength(1);
  const menu = renderToStaticMarkup(<Choices name="This block" lines={[{ id: "a", name: "A" }, "between"]} spot={spot} onChoose={() => {}} onClose={() => {}} />);
  expect(menu).toBe('<div class="menu"><div class="l" role="menu" aria-label="This block"><button type="button" role="menuitem" tabindex="-1"><span>A</span></button><hr/></div></div>');
});

test("a box and a part that opens have the elements of the design", () => {
  const spec = (node: Json) => {
    const own = schema.nodeFromJSON(node);
    return own.type.spec.toDOM!(own);
  };
  const box = (type: string, word: string, tone: string | null): Json => ({ type, attrs: { word, tone, fold: null, next: null }, content: [{ type: "boxTitle" }] });
  expect(spec(box("callout", "warning", "orange"))).toEqual(["div", { class: "callout", "data-callout": "", "data-tone": "orange", role: "note", "aria-label": "Warning" }, 0]);
  // Grey is the ground that a box has by itself. With a tone it would get the corners of a paragraph with a colour.
  expect(spec(box("callout", "note|grey", "grey"))).toEqual(["div", { class: "callout", "data-callout": "", role: "note", "aria-label": "Note" }, 0]);
  expect(spec(box("toggle", "note", null))).toEqual(["div", { "data-type": "details" }, ["div", 0]]);
  expect(spec({ type: "boxTitle" })).toEqual(["summary", 0]);
});
