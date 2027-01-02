import type { JSONContent } from "@tiptap/core";
import { EditorState } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import type { SeenNotes } from "../../handed.ts";
import { atWords } from "./keys.ts";
import { lineBelow, PressBeside, withLines } from "./lines.ts";
import { looks } from "./looks.ts";
import { schema } from "./schema.ts";

/** `#` begins a heading, `^` a tab, `*` a list, and nothing is an empty line. */
const part = (one: string): JSONContent => {
  const words = one.replace(/^[#^*]+/, "");
  const content = words ? [{ type: "text", text: words }] : [];
  if (one.startsWith("#")) return { type: "heading", attrs: { level: /^#+/.exec(one)![0].length }, content };
  if (one.startsWith("^")) return { type: "heading", attrs: { level: 2, tab: words }, content };
  if (one === "---") return { type: "horizontalRule" };
  return one.startsWith("*") ? { type: "bulletList", content: [{ type: "listItem", content: [{ type: "paragraph", content }] }] } : { type: "paragraph", content };
};
const docOf = (all: string[]) => schema.nodeFromJSON({ type: "doc", content: all.map(part) });
const words = (doc: ReturnType<typeof docOf>) => doc.content.content.map((one) => one.textContent);
const laid = (all: string[]) => withLines(docOf(all).content.content).map((one) => one.textContent);

/// Scenario: web-pages: A line under each heading
test("a heading with nothing below it has a line to write in", () => {
  expect(laid(["##What we talked about", "##What we decided"])).toEqual(["What we talked about", "", "What we decided", ""]);
  expect(laid(["##Steps", "one", "##Why"])).toEqual(["Steps", "one", "Why", ""]);
  // The heading below it belongs to it, so there is something.
  expect(laid(["##Steps", "###First", "one"])).toEqual(["Steps", "First", "one"]);
  expect(laid(["##Steps", "^Costs", "##Rent", "one"])).toEqual(["Steps", "", "Costs", "Rent", "one"]);
  expect(laid([])).toEqual([]);
});

test("the cursor begins in the first line, and not in the heading above it", () => {
  const begins = (all: string[]) => {
    const state = EditorState.create({ schema, doc: docOf(all) });
    const { $from } = state.apply(atWords(state)).selection;
    return [$from.index(0), $from.parentOffset];
  };
  expect(begins(["##What we decided", "", "##Why", ""])).toEqual([1, 0]);
  expect(begins(["##What we decided", "Tea", ""])).toEqual([0, 0]);
  expect(begins(["Tea", ""])).toEqual([0, 0]);
});

/// Scenario: web-pages: A press beside the text
test("a press in a gap or below the text comes into a line there, and never before the next heading", () => {
  const pressed = (all: string[], above: number) => {
    let state = EditorState.create({ schema, doc: docOf(all) });
    lineBelow(above)(state, (tr) => (state = state.apply(tr)));
    state = state.apply(state.tr.insertText("|"));
    return words(state.doc);
  };
  expect(pressed(["##Notes", "", "##Why"], 1)).toEqual(["Notes", "|", "Why"]);
  expect(pressed(["##Notes", "##Why"], 0)).toEqual(["Notes", "|", "Why"]);
  expect(pressed(["##Notes", "Tea", "##Why"], 1)).toEqual(["Notes", "Tea|", "Why"]);
  expect(pressed(["##Notes", "*Tea", "##Why"], 1)).toEqual(["Notes", "Tea|", "Why"]);
  expect(pressed(["##Notes", "---", "##Why"], 1)).toEqual(["Notes", "", "|", "Why"]);
  // Below all of it there is room for a new line.
  expect(pressed(["##Notes", "Tea"], 1)).toEqual(["Notes", "Tea", "|"]);
  expect(pressed(["##Notes", ""], 1)).toEqual(["Notes", "|"]);
});

/// Scenario: web-pages: A press beside the text
test("a press belongs to the gap where the button went down, also if the page moves before it comes up", () => {
  let state = EditorState.create({ schema, doc: docOf(["##What we talked about", "We met", "##What we decided", ""]) });
  const press = new PressBeside(() => state, (tr) => void (state = state.apply(tr)));
  press.down(1);
  expect(press.up(true)).toBe(true);
  expect(state.selection.$from.parent.textContent).toBe("We met");
  expect(state.selection.$from.parentOffset).toBe("We met".length);
  // Whoever chose words with it, or pressed on words, meant no gap. A press counts once.
  press.down(1);
  expect(press.up(false)).toBe(false);
  expect(press.up(true)).toBe(false);
  press.down(undefined);
  expect(press.up(true)).toBe(false);
  // What came in while the button was down does not take its place.
  press.down(1);
  state = state.apply(state.tr.insert(0, docOf(["Somebody else wrote this"]).child(0)));
  expect(press.up(true)).toBe(true);
  expect(state.selection.$from.parent.textContent).toBe("We met");
});

/// Scenario: task-plans: A person types in it
test("the lines of a plan that the server reads are small, and name their step", () => {
  const item = (...lines: string[]): JSONContent => ({ type: "listItem", content: lines.map((text) => ({ type: "paragraph", content: [{ type: "text", text }] })) });
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "orderedList", content: [item("Write the page. From files."), { type: "listItem", content: [{ type: "paragraph", content: [{ type: "text", text: "Read it." }] }, { type: "bulletList", content: [item("After: Write the page")] }] }] }] });
  const state = EditorState.create({ schema, doc });
  const drawn = (isPlan: boolean) => looks(state, false, new Set(), isPlan).map((one) => (one as unknown as { type: { attrs: Record<string, string> } }).type.attrs);
  expect(drawn(true)).toEqual([{ class: "read-line" }, { nodeName: "a", class: "to-step", "data-step": "Write the page" }]);
  expect(drawn(false)).toEqual([]);
});

/// Scenario: task-plans: The yes
test("a note about a step stands at its end, and is no part of the text", () => {
  const item = (text: string): JSONContent => ({ type: "listItem", content: [{ type: "paragraph", content: [{ type: "text", text }] }] });
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "orderedList", content: [item("One."), item("Two.")] }] });
  const [note, ...more] = looks(EditorState.create({ schema, doc }), false, new Set(), true, [[], ["It names no place."]]);
  expect(more).toEqual([]);
  // Inside the second step, behind its words.
  expect(note!.from).toBe(doc.content.size - 2);
  expect(doc.textContent).toBe("One.Two.");
});

/// Scenario: work-pages: The agent went through them
test("what an agent saw is drawn beside its box, and is no part of the text", () => {
  const item = (words: string, done: boolean | null) => ({ type: "listItem", attrs: { done }, content: [{ type: "paragraph", content: [{ type: "text", text: words }] }] });
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "bulletList", content: [item("No price in it", false), item("It has a date", true)] }, { type: "bulletList", content: [item("No price in it", null)] }] });
  const seen = new Map([["No price in it", { words: "None found, penna", isBad: false }], ["It has a date", { words: "Nothing said about it", isBad: true }]]);
  const beside = (all?: SeenNotes) => looks(EditorState.create({ schema, doc }), true, new Set(), false, [], all).filter(({ spec }) => String(spec?.["key"] ?? "").startsWith("seen"));
  expect(beside(seen).map(({ spec }) => spec?.["key"])).toEqual(["seen None found, penna", "seen Nothing said about it"]);
  expect(beside(undefined)).toEqual([]);
});
