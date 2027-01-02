import { EditorState, TextSelection } from "@tiptap/pm/state";
import { history, undo } from "@tiptap/pm/history";
import { describe, expect, test } from "vitest";

import { changePart, movePart, putPart, takeOff } from "./adding.ts";
import { LAID } from "./keys.ts";
import { schema } from "./schema.ts";
import { addTab, cutsUnseen, moveTab, nameTab, nowIn, only, sectionAt, tabsIn, takeTabAway, turnTo } from "./tabs.ts";

const words = (text: string) => (text ? [{ type: "text", text }] : []);
const p = (text = "") => ({ type: "paragraph", content: words(text) });
const h = (text: string, tab?: true) => ({ type: "heading", attrs: { level: 2, ...(tab && { tab }) }, content: words(text) });
const part = (title: string) => ({ type: "part", attrs: { show: "tasks", to: "#", title, kind: null, view: null, whole: false } });
const TASKS = { show: "tasks", to: "#", title: "Tasks", kind: null, view: null, whole: false } as const;

function stateOf(content: object[], plugins = [history()]): EditorState {
  return EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content }), plugins });
}
const at = (state: EditorState, block: number, offset = 0) => {
  let place = 0;
  for (let nth = 0; nth < block; nth++) place += state.doc.child(nth).nodeSize;
  return state.apply(state.tr.setSelection(TextSelection.create(state.doc, place + 1 + offset)));
};
const run = (state: EditorState, act: (state: EditorState, dispatch: (tr: EditorState["tr"]) => void) => boolean) => {
  let next = state;
  act(state, (tr) => (next = next.apply(tr)));
  return next;
};
const seen = ({ doc }: EditorState) => doc.content.content.map((one) => (one.type.name === "part" ? `[${one.attrs["title"]}]` : one.attrs["tab"] ? `# ${one.textContent}` : one.textContent));

/// Scenario: web-pages: A person puts tasks into a page
describe("a part is put", () => {
  test("in the place of an empty line, with a line below to write on, and one undo takes it away", () => {
    const before = at(stateOf([p("Above."), p("/ta"), h("Next")]), 1, 3);
    const from = before.selection.from - 3;
    const after = run(before, putPart(TASKS, { from, to: from + 3 }));
    expect(seen(after)).toEqual(["Above.", "[Tasks]", "", "Next"]);
    expect(after.selection.$from.parent.type.name).toBe("paragraph");
    expect(after.selection.$from.index(0)).toBe(2);
    expect(seen(run(after, undo))).toEqual(["Above.", "/ta", "Next"]);
  });
  test("between the words before and after it, and no word is lost", () => {
    const before = at(stateOf([p("Before after")]), 0, 7);
    const { from } = before.selection;
    expect(seen(run(before, putPart(TASKS, { from, to: from })))).toEqual(["Before ", "[Tasks]", "after"]);
  });
  test("after the whole list, if someone asks for it in one", () => {
    const list = { type: "bulletList", content: [{ type: "listItem", content: [p("One")] }, { type: "listItem", content: [p("Two")] }] };
    const state = stateOf([list, p("End.")]);
    const inside = state.apply(state.tr.setSelection(TextSelection.create(state.doc, 4)));
    expect(seen(run(inside, putPart(TASKS, { from: 4, to: 4 })))).toEqual(["OneTwo", "[Tasks]", "End."]);
  });
});

test("nobody can put a part into a box or a list", () => {
  expect(() => schema.nodeFromJSON({ type: "blockquote", content: [part("Tasks")] }).check()).toThrow();
  expect(() => stateOf([part("Tasks")]).doc.check()).not.toThrow();
});

/// Scenario: web-pages: A part shows what belongs to another page
test("a part gets another place, and all else of it stays", () => {
  const state = run(stateOf([p("a"), part("Tasks")]), changePart(3, { to: "/trials" }));
  expect(state.doc.child(1).attrs).toEqual({ ...TASKS, set: null, to: "/trials" });
});

/// Scenario: views: Two pages, two limits
test("what a page sets on a view is there after another change of the text", () => {
  const view = { type: "part", attrs: { show: "view", to: "/views/low", title: "What is low", kind: null, view: null, whole: false, set: { below: "600" } } };
  const state = run(stateOf([p("a"), view]), movePart(3, -1));
  expect(state.doc.toJSON().content[0]).toEqual(view);
});

/// Scenario: web-pages: A part is taken off
test("a part goes up, down and away, and the texts beside it stay", () => {
  const state = stateOf([p("a"), part("Tasks"), p("b")]);
  expect(seen(run(state, movePart(3, -1)))).toEqual(["[Tasks]", "a", "b"]);
  expect(seen(run(state, movePart(3, 1)))).toEqual(["a", "b", "[Tasks]"]);
  expect(movePart(0, -1)(stateOf([part("Tasks")]), () => undefined)).toBe(false);
  const without = run(state, takeOff(3));
  expect(seen(without)).toEqual(["a", "b"]);
  expect(seen(run(without, undo))).toEqual(["a", "[Tasks]", "b"]);
});

const TABS = [p("About it."), h("Lots", true), p("One."), h("Not a tab"), h("Tests", true), p("Two.")];
const tabbed = (now: number) => {
  const state = stateOf(TABS, [history(), only()]);
  return state.apply(turnTo(state, now));
};

/// Scenario: web-pages: A page with two tabs
test("the tabs are the headings with the mark, and the first one is what stands before them", () => {
  const { doc } = stateOf(TABS);
  expect(tabsIn(doc).map(({ name }) => name)).toEqual(["Lots", "Tests"]);
  expect(sectionAt(doc, 0)).toEqual({ from: 0, to: 1 });
  expect(sectionAt(doc, 1)).toEqual({ from: 1, to: 4 });
  expect(sectionAt(doc, 2)).toEqual({ from: 4, to: 6 });
  expect(sectionAt(stateOf([p("a")]).doc, 0)).toEqual({ from: 0, to: 1 });
});

/// Scenario: web-pages: The text of another tab stays
describe("what a person does in one tab", () => {
  test("cannot delete what stands in another", () => {
    const state = tabbed(1);
    const all = state.tr.delete(0, state.doc.content.size);
    expect(cutsUnseen(all, state)).toBe(true);
    expect(state.applyTransaction(all).state.doc.eq(state.doc)).toBe(true);
    // From the end of "Two." into the heading that nobody sees.
    const { doc } = tabbed(2);
    const start = doc.content.size - doc.lastChild!.nodeSize;
    expect(cutsUnseen(tabbed(2).tr.delete(start - 1, start + 1), tabbed(2))).toBe(true);
  });
  test("goes on as always in what they see", () => {
    const state = at(tabbed(1), 2, 4);
    expect(seen(state.apply(state.tr.insertText(" More")))).toContain("One. More");
    const split = state.apply(state.tr.split(state.selection.from));
    expect(split.doc.childCount).toBe(TABS.length + 1);
    expect(sectionAt(split.doc, 1)).toEqual({ from: 1, to: 5 });
  });
  test("does not keep the words of others out", () => {
    const state = tabbed(1);
    const came = state.tr.insertText("New. ", 1).setMeta(LAID, true);
    expect(seen(state.apply(came))[0]).toBe("New. About it.");
  });
});

/// Scenario: web-pages: A new tab
test("a new tab stands behind the others, with a line to write on", () => {
  const state = run(tabbed(0), addTab("Selling"));
  expect(tabsIn(state.doc).map(({ name }) => name)).toEqual(["Lots", "Tests", "Selling"]);
  expect(seen(state).slice(-2)).toEqual(["# Selling", ""]);
  expect(nowIn(state)).toBe(3);
  expect(state.selection.$from.index(0)).toBe(7);
});

test("a tab gets another name and another place with all its text", () => {
  const named = run(tabbed(1), nameTab(1, "All lots"));
  expect(seen(named)[1]).toBe("# All lots");
  const moved = run(tabbed(2), moveTab(2, -1));
  expect(seen(moved)).toEqual(["About it.", "# Tests", "Two.", "# Lots", "One.", "Not a tab"]);
  expect(nowIn(moved)).toBe(1);
});

/// Scenario: web-pages: A tab is taken away
test("a tab that is taken away leaves its text below a heading", () => {
  const state = run(tabbed(2), takeTabAway(2));
  expect(tabsIn(state.doc).map(({ name }) => name)).toEqual(["Lots"]);
  expect(seen(state)).toEqual(["About it.", "# Lots", "One.", "Not a tab", "Tests", "Two."]);
  expect(nowIn(state)).toBe(1);
  expect(tabsIn(run(state, undo).doc)).toHaveLength(2);
});

/// Scenario: web-pages: The text of another tab stays
describe("a tab with nothing in it", () => {
  const cleared = () => {
    const state = tabbed(2);
    const { from, to } = sectionAt(state.doc, 2);
    const place = (nth: number) => state.doc.content.content.slice(0, nth).reduce((sum, one) => sum + one.nodeSize, 0);
    return state.applyTransaction(state.tr.delete(place(from + 1), place(to))).state;
  };
  test("still has a line, and the next words land in it", () => {
    const state = cleared();
    expect(seen(state).slice(-2)).toEqual(["# Tests", ""]);
    expect(state.selection.$from.index(0)).toBe(state.doc.childCount - 1);
    expect(seen(state.apply(state.tr.insertText("Again")))).toEqual([...seen(state).slice(0, -1), "Again"]);
  });
  test("gives back all its words with an undo", () => {
    expect(seen(run(cleared(), undo))).toEqual(seen(tabbed(2)));
  });
  test("gets a line when someone opens it, and nobody who only reads makes one", () => {
    const content = [p("About it."), h("Empty", true)];
    const open = (writes: boolean) => {
      const state = stateOf(content, [history(), only(() => 0, () => writes)]);
      return seen(state.applyTransaction(turnTo(state, 1)).state);
    };
    expect(open(true)).toEqual(["About it.", "# Empty", ""]);
    expect(open(false)).toEqual(["About it.", "# Empty"]);
  });
});
