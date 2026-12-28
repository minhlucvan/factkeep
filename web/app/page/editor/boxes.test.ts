import { EditorState, TextSelection, type Command } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { kindOf, remove, setTone, turnInto } from "./acts.ts";
import { colored } from "./boxes.ts";
import { KEYS } from "./keys.ts";
import { asLinks, asWords } from "./links.ts";
import { looks } from "./looks.ts";
import { flip, isOpenAt, opened } from "./opened.ts";
import { schema, wordsOf } from "./schema.ts";
import { typed } from "./typed.ts";

type Json = { type: string; attrs?: object; content?: Json[]; text?: string };
const p = (words = ""): Json => ({ type: "paragraph", ...(words && { content: [{ type: "text", text: words }] }) });
const title = (words = ""): Json => ({ type: "boxTitle", ...(words && { content: [{ type: "text", text: words }] }) });
const callout = (...content: Json[]): Json => ({ type: "callout", attrs: { word: "tip", tone: "teal", fold: null, next: "wrap" }, content });
const toggle = (fold: "open" | "closed", ...content: Json[]): Json => ({ type: "toggle", attrs: { word: "note", tone: null, fold, next: "wrap" }, content });

const open = (content: Json[], isAll = false) => EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content }), plugins: [opened(() => isAll)] });
function at(state: EditorState, words: string, isBehind = false): EditorState {
  let place = -1;
  state.doc.descendants((node, from) => void (node.text === words && (place = from + (isBehind ? words.length : 0))));
  if (place < 0) throw new Error(`no ${words}`);
  return state.apply(state.tr.setSelection(TextSelection.create(state.doc, place)));
}
function done(state: EditorState, act: Command): EditorState {
  let now = state;
  expect(act(state, (tr) => (now = state.apply(tr)))).toBe(true);
  now.doc.check();
  return now;
}
const press = (state: EditorState, key: string) => done(state, KEYS[key]!);
/** What stands there, each part in brackets. */
const shape = ({ doc }: EditorState) => doc.content.content.map(said).join(" ");
const said = (node: import("@tiptap/pm/model").Node): string => (node.isTextblock ? `${{ boxTitle: "T:", paragraph: "" }[node.type.name] ?? `${node.type.name}:`}${node.textContent}` : `${node.type.name}(${node.content.content.map(said).join(" ")})`);

test("words become a box or a part that opens, and words again", () => {
  const page = open([p("One"), p("Two"), p("Three")]);
  const box = done(at(page, "Two"), turnInto("callout"));
  expect(shape(box)).toBe("One callout(Two) Three");
  // A new one has the look of the design.
  expect(box.doc.child(1).attrs).toEqual({ word: "note|grey", tone: "grey", fold: null, next: "wrap" });
  expect(shape(done(box, turnInto("callout")))).toBe("One Two Three");
  const opens = done(at(page, "Two"), turnInto("toggle"));
  expect(shape(opens)).toBe("One toggle(T:Two) Three");
  expect(opens.doc.child(1).attrs).toEqual({ word: "note", tone: null, fold: "closed", next: "wrap" });
  expect(kindOf(opens)).toBe("toggle");
  expect(shape(done(opens, turnInto("text")))).toBe("One Two Three");
  // Several at once: the first one is the title of the others.
  const two = page.apply(page.tr.setSelection(TextSelection.create(page.doc, 1, 9)));
  expect(shape(done(two, turnInto("toggle")))).toBe("toggle(T:One Two) Three");
  expect(shape(done(two, turnInto("callout")))).toBe("callout(One Two) Three");
});

test("a box holds other parts, which turn in it", () => {
  const page = at(open([callout(title("Mind"), p("Hot"), p("Cold"))]), "Hot");
  expect(shape(done(page, turnInto("h2")))).toBe("callout(T:Mind heading:Hot Cold)");
  expect(shape(done(page, turnInto("bullets")))).toBe("callout(T:Mind bulletList(listItem(Hot)) Cold)");
  expect(shape(done(page, turnInto("toggle")))).toBe("Mind toggle(T:Hot) Cold");
  // Whoever makes one part text again takes the box away, and no word.
  expect(shape(done(page, turnInto("text")))).toBe("Mind Hot Cold");
  const deep = at(open([callout(p("Out"), callout(p("In")))]), "In");
  expect(shape(done(deep, turnInto("text"))), "only the inner one").toBe("callout(Out In)");
  const inside = at(open([toggle("open", title("Hours"), p("9 to 5"), p("closed"))]), "9 to 5");
  expect(kindOf(inside)).toBe("text");
  expect(shape(done(inside, turnInto("todo")))).toBe("toggle(T:Hours bulletList(listItem(9 to 5)) closed)");
  // Signs mean the same in it as anywhere else.
  const signs = at(open([callout(p("- "))]), "- ", true);
  expect(shape(signs.apply(typed(signs)!))).toBe("callout(bulletList(listItem()))");
  // A list around a box is no list of the words in the box.
  const listed = at(open([{ type: "bulletList", content: [{ type: "listItem", attrs: { done: null }, content: [callout(p("Hot"))] }] }]), "Hot");
  expect(shape(done(listed, turnInto("numbers")))).toBe("bulletList(listItem(callout(orderedList(listItem(Hot)))))");
});

test("a heading and code stay what they are in a box and in a quotation", () => {
  const page = open([{ type: "heading", attrs: { level: 2 }, content: [{ type: "text", text: "Tea" }] }, { type: "codeBlock", content: [{ type: "text", text: "ls" }] }, p("b")]);
  expect(shape(done(at(page, "Tea"), turnInto("callout")))).toBe("callout(heading:Tea) codeBlock:ls b");
  const quote = done(at(page, "Tea"), turnInto("quote"));
  expect(shape(quote)).toBe("blockquote(heading:Tea) codeBlock:ls b");
  expect(quote.doc.firstChild?.firstChild?.attrs["level"]).toBe(2);
  expect(shape(done(at(page, "ls"), turnInto("callout")))).toBe("heading:Tea callout(codeBlock:ls) b");
  // As a title it is only words.
  expect(shape(done(at(page, "Tea"), turnInto("toggle")))).toBe("toggle(T:Tea) codeBlock:ls b");
  // What is in such a box already stays in it, with its title and its colour.
  const inside = at(open([callout(title("Mind"), page.doc.child(0).toJSON() as Json, p("b"))]), "Tea");
  const again = done(inside, turnInto("callout"));
  expect(again.doc.eq(inside.doc)).toBe(true);
  const quoted = at(open([{ type: "blockquote", content: [p("a"), page.doc.child(0).toJSON() as Json, p("b")] }]), "Tea");
  expect(done(quoted, turnInto("quote")).doc.eq(quoted.doc)).toBe(true);
  expect(shape(done(inside, turnInto("text")))).toBe("callout(T:Mind Tea b)");
});

test("a part that opens is closed as it is written, and a press shows what is in it", () => {
  const page = open([toggle("closed", title("One"), p("a")), toggle("open", title("Two"), p("b"))]);
  const second = page.doc.child(0).nodeSize;
  expect([isOpenAt(page, 0), isOpenAt(page, second)]).toEqual([false, true]);
  const now = done(page, flip(0));
  expect([isOpenAt(now, 0), isOpenAt(now, second)]).toEqual([true, true]);
  expect(now.doc, "looking changes no page").toBe(page.doc);
  // It stays as it is while someone writes above it, and what comes anew is as it is written.
  const above = now.apply(now.tr.insert(0, schema.nodeFromJSON(toggle("closed", title("New"), p("c")))));
  const size = above.doc.child(0).nodeSize;
  expect([isOpenAt(above, 0), isOpenAt(above, size), isOpenAt(above, size + second)]).toEqual([false, true, true]);
  // Where a person is asked for a yes, no word is hidden.
  const asked = open([toggle("closed", title("One"), p("a"))], true);
  expect(isOpenAt(asked, 0)).toBe(true);
  expect(isOpenAt(asked.apply(asked.tr.insert(0, schema.nodeFromJSON(toggle("closed", title("New"), p("c"))))), 0), "also what someone else writes meanwhile").toBe(true);
});

test("the cursor is never in what is hidden", () => {
  const page = open([toggle("closed", title("One"), p("a")), p("b")]);
  const inside = at(page, "a");
  expect(isOpenAt(inside, 0)).toBe(true);
  const closed = done(inside, flip(0));
  expect(isOpenAt(closed, 0)).toBe(false);
  expect(closed.selection.$from.parent.textContent).toBe("One");
  // The same if only the beginning of what is chosen would be hidden.
  const from = inside.selection.from;
  expect(isOpenAt(page.apply(page.tr.setSelection(TextSelection.create(page.doc, from, page.doc.content.size - 1))), 0)).toBe(true);
  // Words that join what is hidden show it.
  const joined = press(at(page, "b"), "Backspace");
  expect(isOpenAt(joined, 0) || shape(joined) === shape(page)).toBe(true);
  expect(wordsOf(joined.doc).replace(/\s/g, "")).toBe("Oneab");
});

test("Enter goes from the title into the part, and never hides a word", () => {
  const fresh = press(at(open([toggle("closed", title("One")), p("b")]), "One", true), "Enter");
  expect(shape(fresh)).toBe("toggle(T:One ) b");
  expect(isOpenAt(fresh, 0)).toBe(true);
  expect(fresh.selection.$from.parent.type.name).toBe("paragraph");
  // An empty line in it leaves it, as in a list.
  expect(shape(press(fresh, "Enter"))).toBe("toggle(T:One)  b");
  const closed = open([toggle("closed", title("One"), p("a"))]);
  const half = closed.apply(closed.tr.setSelection(TextSelection.create(closed.doc, 4)));
  expect(shape(press(half, "Enter"))).toBe("toggle(T:On a) e");
  const isOpen = done(half, flip(0));
  expect(shape(press(isOpen, "Enter"))).toBe("toggle(T:On e a)");
  expect(shape(press(at(open([callout(title("Mind"), p("Hot"))]), "Mind", true), "Enter"))).toBe("callout(T:Mind  Hot)");
  const empty = open([toggle("closed", title())]);
  expect(shape(press(empty.apply(empty.tr.setSelection(TextSelection.create(empty.doc, 2))), "Enter"))).toBe("");
  // A title is one line.
  expect(JSON.stringify(press(at(open([toggle("closed", title("One"))]), "One", true), "Shift-Enter").doc)).not.toContain("hardBreak");
});

test("Backspace at the beginning takes the box away first, and then the part", () => {
  expect(shape(press(at(open([toggle("open", title("One"), p("a"))]), "One"), "Backspace"))).toBe("One a");
  expect(shape(press(at(open([callout(p("Hot"), p("Cold"))]), "Hot"), "Backspace"))).toBe("Hot Cold");
  expect(shape(press(at(open([callout(p("Hot"), p("Cold"))]), "Cold"), "Backspace"))).toBe("callout(HotCold)");
  expect(shape(press(at(open([toggle("open", title("One"), p("a"))]), "a"), "Backspace"))).toBe("toggle(T:Onea)");
});

test("the key for a to-do opens and closes a part, from its title", () => {
  const page = at(open([toggle("closed", title("One"), p("a"))]), "One");
  expect(isOpenAt(press(page, "Mod-Enter"), 0)).toBe(true);
  expect(isOpenAt(press(press(page, "Mod-Enter"), "Mod-Enter"), 0)).toBe(false);
});

test("a colour changes the word of the box, and keeps what others wrote in it", () => {
  expect([colored("note", "pink"), colored("note|grey", "blue"), colored("my-own|left|red", "teal"), colored("green", "red")]).toEqual(["note|pink", "note|blue", "my-own|left|teal", "green|red"]);
  const page = at(open([p("a"), callout(p("Hot"))]), "a");
  expect(done(page, setTone(1, "red")).doc.child(1).attrs).toEqual({ word: "tip|red", tone: "red", fold: null, next: "wrap" });
  expect(setTone(0, "red")(page), "not built yet for words without a box").toBe(false);
});

test("an empty title says what it is", () => {
  const cursor = (state: EditorState) => state.apply(state.tr.setSelection(TextSelection.create(state.doc, 2)));
  const says = (state: EditorState) => looks(cursor(state), true).map((one) => (one as unknown as { type: { attrs: Record<string, string> } }).type.attrs["data-placeholder"]);
  expect(says(open([toggle("closed", title())]))).toEqual(["Toggle"]);
  expect(says(open([callout(title(), p("a"))]))).toEqual(["Title"]);
});

test("links in a title are links, and go back as words", () => {
  const box = toggle("open", title("See [[Milk]]"), p("[[Oat]]"));
  const shown = asLinks(box, { "[[Milk]]": {}, "[[Oat]]": {} });
  expect(JSON.stringify(shown).match(/"mention"/g)).toHaveLength(2);
  expect(asWords(schema.nodeFromJSON(shown).toJSON())).toEqual(box);
});

test("the whole box goes with the handle", () => {
  expect(shape(done(at(open([toggle("open", title("One"), p("a")), p("b")]), "One"), remove))).toBe("b");
});

test("closed parts open when a yes becomes wanted while the page is open, and can be closed again", () => {
  let isWanted = false;
  const inside = [{ type: "paragraph", content: [{ type: "text", text: "Pay Eve" }] }];
  const content = [{ type: "toggle", content: [{ type: "boxTitle", content: [{ type: "text", text: "More" }] }, ...inside] }] as Json[];
  let state = EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content }), plugins: [opened(() => isWanted)] });
  expect(isOpenAt(state, 0)).toBe(false);
  isWanted = true;
  state = state.apply(state.tr);
  expect(isOpenAt(state, 0)).toBe(true);
  flip(0)(state, (tr) => (state = state.apply(tr)));
  state = state.apply(state.tr);
  expect(isOpenAt(state, 0)).toBe(false);
});
