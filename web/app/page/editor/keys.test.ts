import { EditorState, TextSelection, type Command } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { duplicate, grow, kindOf, KINDS, move, remove, shrink, turnInto } from "./acts.ts";
import { even, KEYS } from "./keys.ts";
import { schema, wordsOf } from "./schema.ts";

type Json = { type: string; attrs?: object; content?: Json[]; text?: string };
const p = (words: string): Json => ({ type: "paragraph", ...(words && { content: [{ type: "text", text: words }] }) });
const list = (done: boolean | null, ...items: string[]): Json => ({ type: "bulletList", content: items.map((words) => ({ type: "listItem", attrs: { done }, content: [p(words)] })) });
const table: Json = { type: "table", content: [["tableHeader", "a", "b"], ["tableCell", "c", "d"]].map(([type = "", ...cells]) => ({ type: "tableRow", content: cells.map((words) => ({ type, content: [p(words)] })) })) };

const open = (...content: Json[]) => EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content }), plugins: [even] });
/** The cursor before these words, or behind them. */
function at(state: EditorState, words: string, isBehind = false): EditorState {
  let place = 0;
  state.doc.descendants((node, from) => void (node.text === words && (place = from + (isBehind ? words.length : 0))));
  return state.apply(state.tr.setSelection(TextSelection.create(state.doc, place)));
}
function press(state: EditorState, ...keys: string[]): EditorState {
  let now = state;
  for (const key of keys) {
    (KEYS[key] as Command)(now, (tr) => (now = now.apply(tr)));
    now.doc.check();
  }
  return now;
}
const shape = ({ doc }: EditorState) => doc.content.content.map((part) => `${part.type.name}:${wordsOf(part)}`);

test("Enter goes on in a list, and leaves it from an empty item", () => {
  const more = press(at(open(list(true, "Milk")), "Milk", true), "Enter");
  expect(more.doc.firstChild?.content.content.map(({ attrs }) => attrs["done"])).toEqual([true, false]);
  expect(shape(press(more, "Enter"))).toEqual(["bulletList:Milk", "paragraph:"]);
  expect(kindOf(press(more, "Enter"))).toBe("text");
});

test("behind a heading comes a paragraph, and in code a line", () => {
  const heading = open({ type: "heading", attrs: { level: 1 }, content: [{ type: "text", text: "Tea" }] });
  expect(shape(press(at(heading, "Tea", true), "Enter"))).toEqual(["heading:Tea", "paragraph:"]);
  const code = open({ type: "codeBlock", content: [{ type: "text", text: "ls" }] });
  expect(shape(press(at(code, "ls", true), "Enter"))).toEqual(["codeBlock:ls\n"]);
  expect(shape(press(at(code, "ls", true), "Mod-Enter"))).toEqual(["codeBlock:ls", "paragraph:"]);
});

test("in a table, Enter goes down and then behind it", () => {
  const once = press(at(open(table), "b"), "Enter");
  expect(once.selection.$from.parent.textContent).toBe("d");
  const out = press(once, "Enter");
  expect(shape(out)).toEqual(["table:a\nb\nc\nd", "paragraph:"]);
  expect(kindOf(out)).toBe("text");
  expect(press(at(open(table, p("next")), "d"), "Enter").selection.$from.parent.textContent).toBe("next");
});

test("a choice over several cells is emptied, and the cells stay", () => {
  const state = at(open(table), "b");
  const { from } = state.selection;
  const over = state.apply(state.tr.setSelection(TextSelection.create(state.doc, from, at(state, "d").selection.from + 1)));
  expect(shape(press(over, "Backspace"))).toEqual(["table:a\n\n\n"]);
  // Whatever else takes words out of several cells leaves rows of one width.
  const written = over.apply(over.tr.insertText("w"));
  expect(new Set(written.doc.firstChild?.content.content.map(({ childCount }) => childCount))).toEqual(new Set([2]));
});

test("Backspace at the beginning takes away what a part is, and then joins it", () => {
  for (const kind of KINDS.filter((one) => one !== "text")) {
    let state = at(open(p("One"), p("Two")), "Two");
    turnInto(kind)(state, (tr) => (state = state.apply(tr)));
    const plain = press(state, "Backspace");
    expect(shape(plain), kind).toEqual(["paragraph:One", "paragraph:Two"]);
    expect(shape(press(plain, "Backspace")), kind).toEqual(["paragraph:OneTwo"]);
  }
});

test("Tab moves an item in and out", () => {
  const state = at(open(list(null, "Milk", "Oat")), "Oat");
  const inside = press(state, "Tab");
  expect(inside.doc.firstChild?.childCount).toBe(1);
  expect(press(inside, "Shift-Tab").doc.eq(state.doc)).toBe(true);
});

test("whatever a person does in any order, the page stays one that the server knows", () => {
  let now = 11;
  const below = (end: number) => (now = (now * 48271) % 2147483647) % end;
  const start = [{ type: "heading", attrs: { level: 1 }, content: [{ type: "text", text: "Tea" }] }, p("One"), list(false, "Milk", "Oat"), table, { type: "blockquote", content: [p("Slowly"), list(null, "x")] }, p("Last")];
  const keeps: [string, Command][] = [...KINDS.map((kind): [string, Command] => [kind, turnInto(kind)]), ["up", move(-1)], ["down", move(1)], ["Tab", KEYS["Tab"]!], ["out", KEYS["Shift-Tab"]!], ["Enter", KEYS["Enter"]!]];
  const changes: [string, Command][] = [["double", duplicate], ["remove", remove], ["row", grow("row")], ["column", grow("column")], ["less", shrink("row")], ["fewer", shrink("column")], ["Backspace", KEYS["Backspace"]!], ["Delete", KEYS["Delete"]!], ["write", (state, dispatch) => (dispatch?.(state.tr.insertText("w")), true)]];
  const letters = (state: EditorState) => [...wordsOf(state.doc).replace(/\s/g, "")].sort().join("");
  let did = 0;
  for (let turn = 0; turn < 400; turn++) {
    let state = open(...start);
    const way: string[] = [];
    for (let step = 0; step < 12; step++) {
      const [one, other] = [below(state.doc.content.size + 1), below(4) ? 0 : below(state.doc.content.size + 1)];
      state = state.apply(state.tr.setSelection(TextSelection.between(state.doc.resolve(one), state.doc.resolve(other || one))));
      const { empty } = state.selection;
      const isKept = below(4) > 0;
      const [name, act] = isKept ? keeps[below(keeps.length)]! : changes[below(changes.length)]!;
      const before = letters(state);
      way.push(name);
      const was = state;
      act(state, (tr) => (state = state.apply(tr)));
      if (state !== was) did++;
      expect(() => state.doc.check(), way.join(", ")).not.toThrow();
      state.doc.descendants((node) => {
        // What `editor.rs` refuses, or would write in another way.
        if (/^table(Cell|Header)$/.test(node.type.name)) expect(node.content.content.every(({ type }) => type.name === "paragraph"), way.join(", ")).toBe(true);
        if (node.type.name === "table") expect(new Set(node.content.content.map(({ childCount }) => childCount)).size, way.join(", ")).toBe(1);
      });
      if (isKept && (name !== "Enter" || empty)) expect(letters(state), `${way.join(", ")}: no letter is lost`).toBe(before);
    }
  }
  expect(did).toBeGreaterThan(2_000);
});
