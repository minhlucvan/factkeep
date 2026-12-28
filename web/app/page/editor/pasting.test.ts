import { AllSelection, EditorState, TextSelection } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { duplicate } from "./acts.ts";
import { guard, KEYS, LAID, textOnly } from "./keys.ts";
import { copied, pasted } from "./pasting.ts";
import { schema, wordsOf } from "./schema.ts";

type Json = { type: string; attrs?: object; content?: Json[]; text?: string };
const p = (words: string): Json => ({ type: "paragraph", ...(words && { content: [{ type: "text", text: words }] }) });
const front: Json = { type: "front", attrs: { text: "price: 2" } };
const table: Json = { type: "table", content: [["tableHeader", "a", "b"], ["tableCell", "c", "d"]].map(([type = "", ...cells]) => ({ type: "tableRow", content: cells.map((words) => ({ type, content: [p(words)] })) })) };
const open = (...content: Json[]) => {
  const state = EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content }), plugins: [guard] });
  return state.apply(state.tr.setSelection(TextSelection.atEnd(state.doc)));
};
const clipboard = (given: Record<string, string>) => ({ types: Object.keys(given), getData: (type: string) => given[type] ?? "" });
function paste(state: EditorState, given: Record<string, string>) {
  const made = pasted(state, clipboard(given));
  const now = made ? state.apply(made.tr) : state;
  now.doc.check();
  return { now, isWhole: made?.isWhole };
}
const shape = ({ doc }: EditorState) => doc.content.content.map((part) => `${part.type.name}:${wordsOf(part)}`);
const all = (state: EditorState) => state.apply(state.tr.setSelection(new AllSelection(state.doc)));

test("words of others stay words, in their paragraphs, and lost form is said", () => {
  const { now, isWhole } = paste(open(p("T")), { "text/html": "<b onclick=run()>Pay</b><img src=//x.test/a>", "text/plain": "Pay now\r\n\r\nor\tlater" });
  expect([shape(now), isWhole]).toEqual([["paragraph:TPay now", "paragraph:or later"], false]);
  expect(paste(open(p("T")), { "text/plain": "ea" })).toMatchObject({ isWhole: true });
  expect(pasted(open(p("T")), clipboard({ "text/html": "<img src=x>" }))).toBeUndefined();
});

test("cells of a spreadsheet become a table, and in code they stay as they are", () => {
  const cells = { "text/plain": "Tea\tPrice\nMint\t2\n", "text/html": "<table></table>" };
  expect(shape(paste(open(p("")), cells).now)).toContain("table:Tea\nPrice\nMint\n2");
  const code = open({ type: "codeBlock", content: [{ type: "text", text: "x" }] });
  expect(shape(paste(code, cells).now)).toEqual(["codeBlock:xTea\tPrice\nMint\t2\n"]);
});

test("a table copied from our page is a table with the same cells", () => {
  const given = copied(all(open(front, p("Tea"), table)));
  expect(given["text/plain"]).toBe("Tea\n\na\nb\nc\nd");
  const { now } = paste(open(p("")), given);
  expect(shape(paste(open({ type: "codeBlock", content: [{ type: "text", text: "x" }] }), given).now)).toEqual([`codeBlock:x${given["text/plain"]}`]);
  // The properties stay with their own page.
  expect(shape(now).filter((one) => !one.endsWith(":"))).toEqual(["paragraph:Tea", "table:a\nb\nc\nd"]);
  expect(now.doc.children.find(({ type }) => type.name === "table")?.eq(schema.nodeFromJSON(table))).toBe(true);
});

test("something that says it is ours and is not brings only its words", () => {
  for (const ours of ["{", "null", '{"content":[{"type":"script"}]}', '{"content":[{"type":"table"}]}']) {
    expect(shape(paste(open(p("T")), { "application/x-factkeep-parts": ours, "text/plain": "ea" }).now), ours).toEqual(["paragraph:Tea"]);
  }
});

test("nobody takes the hidden properties away without seeing it", () => {
  const state = open(front, p("Tea"), p("Mint"));
  expect(shape(paste(all(state), { "text/plain": "New" }).now)).toEqual(["front:price: 2", "paragraph:New"]);
  const gone = all(state).tr.deleteSelection();
  expect(shape(state.applyTransaction(gone).state)).toEqual(shape(state));
  // What the server says is laid in, whatever it is.
  expect(shape(state.applyTransaction(gone.setMeta(LAID, true)).state)[0]).not.toBe("front:price: 2");
  let chosen = state;
  KEYS["Mod-a"]!(state, (tr) => (chosen = state.apply(tr)));
  expect(shape(chosen.apply(chosen.tr.deleteSelection()))).toEqual(["front:price: 2", "paragraph:"]);
  for (const words of ["Tea", ""]) {
    const page = open(front, p(words), p("Mint"));
    const start = page.apply(page.tr.setSelection(TextSelection.create(page.doc, page.doc.firstChild!.nodeSize + 1)));
    let now = start;
    KEYS["Backspace"]!(start, (tr) => (now = now.apply(tr)));
    expect([shape(now), now.selection.eq(start.selection)]).toEqual([shape(page), true]);
  }
  expect(textOnly(open(p("Tea")))).toBeUndefined();
});

const priced: Json = { type: "paragraph", content: [{ type: "text", text: "Milk is " }, { type: "text", text: "1.50", marks: [{ type: "value", attrs: { cite: 0, shown: "1.50", stored: "1.20" } }] }] } as Json;
test("a copied value is the words that one sees, and not the old ones that its page has", () => {
  const { now } = paste(open(p("")), copied(all(open(priced))));
  expect(JSON.stringify(now.doc.toJSON())).toContain('"text":"Milk is 1.50"');
  // Also from a page that is still open as it was before.
  const old = JSON.stringify({ content: [priced] });
  expect(JSON.stringify(paste(open(p("")), { "application/x-factkeep-parts": old }).now.doc.toJSON())).not.toContain("1.20");
  let twice = open(priced);
  duplicate(twice, (tr) => (twice = twice.apply(tr)));
  expect(JSON.stringify(twice.doc.toJSON()).match(/1\.20/g)).toHaveLength(1);
  expect(shape(twice)).toEqual(["paragraph:Milk is 1.50", "paragraph:Milk is 1.50"]);
});
