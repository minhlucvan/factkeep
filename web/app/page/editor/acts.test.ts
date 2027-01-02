import type { Editor } from "@tiptap/core";
import type { Command, EditorState, Transaction } from "@tiptap/pm/state";
import { EditorState as State, Selection, TextSelection } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { BLOCKS, cellBeside, duplicate, grow, insert, KINDS, kindOf, lineBreak, move, remove, shrink, turnInto, type Kind } from "./acts.ts";
import { add, offersFor } from "./offers.ts";
import { found, slash } from "./slash.ts";
import { schema, wordsOf } from "./schema.ts";
import { typed } from "./typed.ts";

type Json = { type: string; attrs?: object; content?: Json[]; text?: string; marks?: Json[] };
const text = (words: string, ...marks: string[]): Json => ({ type: "text", text: words, ...(marks.length && { marks: marks.map((type) => ({ type })) }) });
const p = (...content: (Json | string)[]): Json => ({ type: "paragraph", content: content.map((one) => (typeof one === "string" ? text(one) : one)) });
const li = (done: boolean | null, ...content: Json[]): Json => ({ type: "listItem", attrs: { done }, content });
const cell = (type: string, words: string): Json => ({ type, content: [words ? p(words) : { type: "paragraph" }] });
const PAGE: Json[] = [
  { type: "front", attrs: { text: "---\nprice: 2\n---\n" } },
  { type: "heading", attrs: { level: 2 }, content: [text("Opening")] },
  p("Tea ", text("now", "bold"), { type: "hardBreak" }, "or", { type: "wrap" }, { type: "asIsWords", attrs: { text: "<kbd>x</kbd>" } }),
  { type: "bulletList", content: [li(null, p("Milk"), { type: "bulletList", content: [li(null, p("Oat"))] }), li(null, p("Bread"))] },
  { type: "blockquote", content: [p("Slowly")] },
  { type: "codeBlock", attrs: { language: "sh" }, content: [text("a\nb")] },
  { type: "asIs", attrs: { text: "<div>odd</div>" } },
  { type: "table", content: [{ type: "tableRow", content: [cell("tableHeader", "Name"), cell("tableHeader", "Left")] }, { type: "tableRow", content: [cell("tableCell", "Mint"), cell("tableCell", "")] }] },
];

const open = (content: Json[], from?: number, to?: number): EditorState => {
  const doc = schema.nodeFromJSON({ type: "doc", content });
  const state = State.create({ doc });
  return from === undefined ? state : state.apply(state.tr.setSelection(TextSelection.create(doc, from, to)));
};
/** The state with the cursor before these words, or from there to behind the other ones. */
function at(content: Json[], words: string, until = ""): EditorState {
  let [from, to] = [-1, -1];
  open(content).doc.descendants((node, place) => {
    if (from < 0 && node.text?.includes(words)) from = place + node.text.indexOf(words);
    if (until && node.text?.includes(until)) to = place + node.text.indexOf(until) + until.length;
  });
  if (from < 0) throw new Error(`no ${words}`);
  return open(content, from, to < 0 ? from : to);
}
function done(state: EditorState, act: Command): EditorState {
  let now = state;
  expect(act(state, (tr) => (now = state.apply(tr)))).toBe(true);
  now.doc.check();
  return now;
}
/** The parts of a page in short: what each is, and its words. */
const said = ({ doc }: EditorState): string[] => doc.content.content.map((part) => `${kindName(part)}: ${wordsOf(part)}`);
const kindName = (part: import("@tiptap/pm/model").Node) => (part.type.name === "heading" ? `h${part.attrs["level"]}` : part.type.name);
const only = (kind: Kind, state: EditorState) => said(done(state, turnInto(kind)));

test("a paragraph turns into each kind and back", () => {
  const page = [p("One"), p("Two"), p("Three")];
  for (const kind of KINDS) {
    const turned = done(at(page, "Two"), turnInto(kind));
    expect(kindOf(turned), kind).toBe(kind);
    expect(wordsOf(turned.doc)).toBe("One\nTwo\nThree");
    expect(turned.selection.$from.parent.textContent, "the cursor stays in its words").toBe("Two");
    if (kind !== "text") expect(said(done(turned, turnInto(kind))), `${kind} again is text`).toEqual(["paragraph: One", "paragraph: Two", "paragraph: Three"]);
  }
});

test("several parts turn together", () => {
  const page = [p("One"), p("Two"), p("Three")];
  expect(only("bullets", at(page, "One", "Two"))).toEqual(["bulletList: One\nTwo", "paragraph: Three"]);
  expect(only("h1", at(page, "Two", "Three"))).toEqual(["paragraph: One", "h1: Two", "h1: Three"]);
});

test("one item of a list turns, and the others stay a list", () => {
  const page = [{ type: "bulletList", content: [li(null, p("One")), li(null, p("Two")), li(null, p("Three"))] }];
  expect(only("h2", at(page, "Two"))).toEqual(["bulletList: One", "h2: Two", "bulletList: Three"]);
  const todo = done(at(page, "Two"), turnInto("todo"));
  expect(todo.doc.firstChild?.content.content.map(({ attrs }) => attrs["done"])).toEqual([false, false, false]);
  expect(only("numbers", at(page, "Two"))).toEqual(["orderedList: One\nTwo\nThree"]);
});

test("no word and no look is lost, whatever turns into what", () => {
  const words = (state: EditorState) => wordsOf(state.doc).replace(/\s+/g, " ").trim();
  for (const place of ["Opening", "now", "Milk", "Oat", "Bread", "Slowly", "a\nb"]) {
    for (const first of KINDS) {
      for (const second of KINDS) {
        const state = at(PAGE, place);
        const once = done(state, turnInto(first));
        const twice = done(once, turnInto(second));
        for (const now of [once, twice]) expect(words(now), `${place}: ${first}, ${second}`).toBe(words(state));
      }
    }
  }
  const bold = done(at(PAGE, "now"), turnInto("bullets"));
  expect(JSON.stringify(bold.doc)).toContain('"bold"');
});

test("what stands in a table or as it is written turns into nothing", () => {
  const act = turnInto("h1");
  expect(act(at(PAGE, "Mint"))).toBe(false);
  const state = open(PAGE);
  expect(act(state.apply(state.tr.setSelection(Selection.atStart(state.doc))))).toBe(false);
});

test("a part moves with the keyboard and keeps all that it is", () => {
  const state = at(PAGE, "Milk");
  const list = state.doc.child(3);
  const up = done(state, move(-1));
  expect(up.doc.child(2)).toBe(list);
  expect(up.selection.$from.parent.textContent).toBe("Milk");
  expect(done(up, move(1)).doc.eq(state.doc)).toBe(true);
  // Nothing goes above the properties, and nothing leaves the page.
  expect(move(-1)(at(PAGE, "Opening"))).toBe(false);
  expect(move(1)(at(PAGE, "Mint"))).toBe(false);
  const two = done(at([p("One"), p("Two"), p("Three")], "Two", "Three"), move(-1));
  expect(said(two)).toEqual(["paragraph: Two", "paragraph: Three", "paragraph: One"]);
  expect(two.selection.$to.parent.textContent).toBe("Three");
});

test("a part is doubled and removed", () => {
  const page = [p("One"), p("Two")];
  expect(said(done(at(page, "One"), duplicate))).toEqual(["paragraph: One", "paragraph: One", "paragraph: Two"]);
  expect(said(done(at(page, "One"), remove))).toEqual(["paragraph: Two"]);
  expect(said(done(at([p("One")], "One"), remove)), "one can write on").toEqual(["paragraph: "]);
});

test("the menu puts each block where the sign was typed", () => {
  for (const { id } of BLOCKS) {
    const alone = at([p("One"), p("/he"), p("Two")], "/he");
    const typedHere = alone.apply(alone.tr.setSelection(TextSelection.create(alone.doc, alone.selection.from + 3)));
    const asked = slash(typedHere)!;
    const now = done(typedHere, insert(id, asked));
    expect(wordsOf(now.doc), id).not.toContain("/he");
    expect(now.doc.childCount, id).toBe(id === "line" || id === "table" ? 3 + Number(id === "line") : 3);
    // Behind words it comes below them.
    const behind = at([p("One /he")], "/he");
    const end = behind.apply(behind.tr.setSelection(TextSelection.create(behind.doc, behind.selection.from + 3)));
    const below = done(end, insert(id, slash(end)!));
    expect(wordsOf(below.doc.firstChild!), id).toBe("One ");
    expect(below.doc.childCount, id).toBeGreaterThan(1);
    expect(below.selection.$from.index(0), `${id}: the cursor is in what is new`).toBeGreaterThan(0);
  }
});

/// Scenario: web-pages: A link from the menu
test("the menu offers a link to a page first for that word, and it goes on with the pages", () => {
  const offers = found("link", offersFor({}));
  expect(offers[0]).toMatchObject({ id: "link", name: "A link to a page" });
  let state = at([p("See /link")], "/link");
  state = state.apply(state.tr.setSelection(TextSelection.create(state.doc, state.selection.from + 5)));
  add({ get state() { return state; }, view: { dispatch: (tr: Transaction) => (state = state.apply(tr)) } } as unknown as Editor, offers[0]!, slash(state)!, { onTab: () => undefined, onAdded: () => undefined });
  expect([wordsOf(state.doc), slash(state)]).toEqual(["See @", { sign: "@", from: 5, to: 6, query: "" }]);
  // From the button below the text it gets a line of its own.
  const end = state.doc.content.size;
  add({ get state() { return state; }, view: { dispatch: (tr: Transaction) => (state = state.apply(tr)) } } as unknown as Editor, offers[0]!, { from: end, to: end }, { onTab: () => undefined, onAdded: () => undefined });
  expect([state.doc.childCount, slash(state)?.query]).toEqual([2, ""]);
});

test("a sign asks for the menu only at the beginning of a word", () => {
  const query = (words: string, content = [p(words)]) => {
    const { doc } = open(content);
    return slash(open(content, doc.content.size - 1))?.query;
  };
  expect(query("/")).toBe("");
  expect(query("Tea /head")).toBe("head");
  expect(query("Tea /bullet li")).toBe("bullet li");
  for (const words of ["and/or", "/ tea", "Tea", "1/2", "/a\u00a0long sentence that goes on for a while"]) expect(query(words), words).toBeUndefined();
  expect(query("", [{ type: "codeBlock", content: [text("/etc")] }])).toBeUndefined();
  expect(found("head").map(({ id }) => id)).toEqual(["h1", "h2", "h3"]);
  expect(found("check")[0]?.id).toBe("todo");
  expect(found("").length).toBe(BLOCKS.length);
  expect(found("zzz")).toEqual([]);
});

test("signs that are typed make a part", () => {
  const after = (before: string, last: string, content: Json[] = [p(before)]) => {
    const state = at(content, before);
    const end = state.selection.from + before.length;
    const now = state.apply(state.tr.insertText(last, end));
    const behind = now.apply(now.tr.setSelection(TextSelection.create(now.doc, end + last.length)));
    const tr = typed(behind);
    return tr && behind.apply(tr);
  };
  for (const [signs, kind] of [["#", "h1"], ["##", "h2"], ["###", "h3"], ["-", "bullets"], ["*", "bullets"], ["1.", "numbers"], ["[]", "todo"], ["[ ]", "todo"], [">", "quote"]] as const) {
    const now = after(signs, " ");
    expect(now && kindOf(now), signs).toBe(kind);
    expect(wordsOf(now!.doc)).toBe("");
  }
  expect(kindOf(after("``", "`")!)).toBe("code");
  expect(said(after("--", "-")!)).toEqual(["horizontalRule: ", "paragraph: "]);
  expect(JSON.stringify(after("say **tea*", "*")!.doc)).toContain('"marks":[{"type":"bold"}],"text":"tea"');
  expect(JSON.stringify(after("say `tea", "`")!.doc)).toContain('"marks":[{"type":"code"}],"text":"tea"');
  expect(after("Tea #", " ")).toBeNull();
  expect(after("2 * 3 ", "*")).toBeNull();
  // A heading can have looks too. What stands in code means nothing.
  expect(JSON.stringify(after("a **tea*", "*", [{ type: "heading", attrs: { level: 1 }, content: [text("a **tea*")] }])!.doc)).toContain('"bold"');
  expect(after("a **tea*", "*", [{ type: "codeBlock", content: [text("a **tea*")] }])).toBeNull();
  expect(after("a *tea", "*", [p(text("a *tea", "code"))])).toBeNull();
  expect(after("#", " ", [{ type: "codeBlock", content: [text("#")] }])).toBeNull();
});

test("a table grows and shrinks, and keeps one width", () => {
  const rows = (state: EditorState) => {
    const all: string[][] = [];
    state.doc.descendants((node) => void (node.type.name === "tableRow" && all.push(node.content.content.map(wordsOf))));
    return all;
  };
  const state = at(PAGE, "Mint");
  expect(rows(done(state, grow("row")))).toEqual([["Name", "Left"], ["Mint", ""], ["", ""]]);
  expect(rows(done(state, grow("column")))).toEqual([["Name", "", "Left"], ["Mint", "", ""]]);
  expect(rows(done(state, shrink("column")))).toEqual([["Left"], [""]]);
  expect(rows(done(state, shrink("row")))).toEqual([["Name", "Left"]]);
  // The first row says what the columns are. Without a row or a column there is no table.
  expect(shrink("row")(at(PAGE, "Name"))).toBe(false);
  expect(shrink("column")(done(state, shrink("column")))).toBe(false);
  const next = done(done(state, cellBeside(1)), cellBeside(1));
  expect(rows(next)).toEqual([["Name", "Left"], ["Mint", ""], ["", ""]]);
  expect(cellBeside(-1)(at(PAGE, "Name"))).toBe(false);
  expect(done(state, cellBeside(-1)).selection.$from.parent.textContent).toBe("Left");
});

test("a new line stays out where the page cannot keep it", () => {
  expect(wordsOf(done(at([p("Tea now")], "now"), lineBreak).doc)).toBe("Tea \nnow");
  for (const place of ["Opening", "Mint"]) expect(done(at(PAGE, place), lineBreak).doc.eq(at(PAGE, place).doc), place).toBe(true);
});
