import { closeHistory, history, undo } from "@tiptap/pm/history";
import { EditorState as State, TextSelection, type Command, type EditorState } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { duplicate, move, remove } from "./acts.ts";
import { chosenParts, go, nextWider, PartsSelection, pickUp, take, wordsIn } from "./parts.ts";
import { schema, wordsOf } from "./schema.ts";

const line = (words: string) => ({ type: "paragraph", ...(words && { content: [{ type: "text", text: words }] }) });
const head = (level: number, words: string) => ({ type: "heading", attrs: { level }, content: [{ type: "text", text: words }] });
const PAGE = [{ type: "front", attrs: { text: "---\nprice: 2\n---\n" } }, line("Red"), head(2, "Sow"), line("In May"), head(3, "Warm"), line("Under glass"), head(2, "Sell"), line("At the gate")];

const page = (cursor = "In May", content: object[] = PAGE): EditorState => {
  const doc = schema.nodeFromJSON({ type: "doc", content });
  let at = 1;
  doc.descendants((node, place) => void (node.text === cursor && (at = place + 1)));
  const state = State.create({ doc, plugins: [history()] });
  return state.apply(state.tr.setSelection(TextSelection.create(doc, at)));
};
function done(state: EditorState, ...acts: Command[]): EditorState {
  let now = state;
  for (const act of acts) act(now, (tr) => (now = now.apply(tr)));
  now.doc.check();
  return now;
}
const said = (state: EditorState) => state.doc.content.content.slice(1).map(wordsOf);
const chosen = (state: EditorState) => {
  const own = chosenParts(state);
  return own && [own.from, own.to];
};

/// Scenario: keyboard: Three parts of a page
test("X takes the part with the cursor, then all below its heading, then the whole text", () => {
  const one = done(page(), take());
  expect(one.selection).toBeInstanceOf(PartsSelection);
  expect([chosen(one), wordsIn(one)]).toEqual([[3, 4], "In May"]);
  const wide = done(one, nextWider);
  expect(wordsIn(wide)).toBe("Sow\n\nIn May\n\nWarm\n\nUnder glass");
  const all = done(wide, nextWider);
  expect(chosen(all), "never the properties").toEqual([1, 8]);
  expect(chosen(done(all, nextWider))).toEqual([1, 8]);
  expect(chosen(done(page("Red"), take(), nextWider)), "without a heading it is the whole text").toEqual([1, 8]);
});

test("the arrows go to another part, and with Shift they take in more or less", () => {
  const one = done(page(), take());
  expect([chosen(done(one, go(1))), chosen(done(one, go(-1)))]).toEqual([[4, 5], [2, 3]]);
  const three = done(one, go(1, true), go(1, true));
  expect(chosen(three)).toEqual([3, 6]);
  expect(chosen(done(three, go(-1, true))), "the way back gives one up").toEqual([3, 5]);
  expect(chosen(done(three, go(-1, true), go(-1, true), go(-1, true)))).toEqual([2, 4]);
  expect(chosen(done(three, go(1))), "behind the last one").toEqual([6, 7]);
  const first = done(page("Red"), take());
  expect(go(-1)(first)).toBe(false);
});

test("what is done to one part is done to all that are selected", () => {
  const two = done(page(), take(), go(1, true));
  expect(said(done(two, remove))).toEqual(["Red", "Sow", "Under glass", "Sell", "At the gate"]);
  expect(said(done(two, duplicate)).slice(1, 7)).toEqual(["Sow", "In May", "Warm", "In May", "Warm", "Under glass"]);
  const moved = done(two, move(1));
  expect(said(moved)).toEqual(["Red", "Sow", "Under glass", "In May", "Warm", "Sell", "At the gate"]);
  expect([moved.selection instanceof PartsSelection, chosen(moved)]).toEqual([true, [4, 6]]);
  expect(two.selection.content().content.childCount).toBe(2);
});

/// Scenario: keyboard: Carrying a part
test("carrying is one step to take back, however far it went", () => {
  const one = done(page(), take());
  const writes = done(one, (state, dispatch) => (dispatch?.(state.tr.insertText("!", 3)), true));
  const carries = pickUp();
  const far = done(writes, carries(1), carries(1), carries(-1), carries(1));
  expect(said(far)).toEqual(["R!ed", "Sow", "Warm", "Under glass", "In May", "Sell", "At the gate"]);
  const back = done(far, undo);
  expect(said(back)).toEqual(["R!ed", "Sow", "In May", "Warm", "Under glass", "Sell", "At the gate"]);
  expect(chosen(back)).toEqual([3, 4]);
  expect(said(done(back, undo))[0]).toBe("Red");
});

test("two deletions one after the other are two steps to take back", () => {
  const cut: Command = (state, dispatch) => remove(state, (tr) => dispatch?.(closeHistory(tr)));
  const two = done(page(), take(), cut, take(), cut);
  expect(said(two)).toHaveLength(5);
  expect(said(done(two, undo))).toHaveLength(6);
});

test("what others change meanwhile leaves the same parts selected, or lets go of what is gone", () => {
  const one = done(page(), take());
  const { doc, tr } = one;
  const at = doc.child(0).nodeSize;
  expect(chosen(one.apply(tr.insert(at, schema.nodeFromJSON(line("New")))))).toEqual([4, 5]);
  const { from, to } = one.selection;
  const gone = one.apply(one.tr.delete(from, to));
  expect(gone.selection).not.toBeInstanceOf(PartsSelection);
});
