import { expect, test } from "vitest";

import { begun, changed, isFor, pieceAt, sent, typed, without, type Asked } from "./asked.ts";

const asked = (...pieces: Partial<Asked["pieces"][number]>[]): Asked => ({ ...begun(null), pieces: pieces.map((one) => ({ title: "", text: "", agent: "", begins: "after", ...one })) });

test("a task goes out with its title, and with the title again where nobody wrote a text", () => {
  expect(sent(asked({ title: "  Report \n of  week 48 ", text: " Three lines.\n" }))).toEqual([{ name: "t1", title: "Report of week 48", goal: "Three lines.", after: [] }]);
  expect(sent(asked({ title: "Count", agent: "agents/writer" }))).toEqual([{ name: "t1", title: "Count", goal: "Count", after: [], for: "agents/writer" }]);
});

test("one after another, and several at once with one that joins them", () => {
  const after = (...begins: Asked["pieces"][number]["begins"][]) => sent(asked(...begins.map((one, at) => ({ title: `T${at}`, begins: one })))).map((one) => one.after);
  expect(after("after", "after", "after")).toEqual([[], ["t1"], ["t2"]]);
  expect(after("after", "with", "with", "after")).toEqual([[], [], [], ["t1", "t2", "t3"]]);
  expect(after("with", "after", "with", "after")).toEqual([[], ["t1"], ["t1"], ["t2", "t3"]]);
});

test("what is true of all of them, and the pages for the first ones only", () => {
  const all = sent({ ...asked({ title: "A" }, { title: "B", begins: "with" }, { title: "C" }), needsYes: true, scope: " prices ", reads: "reports/weekly\n\n teas/zhu " });
  expect(all.map(({ needs_yes, scope }) => [needs_yes, scope])).toEqual([[true, "prices"], [true, "prices"], [true, "prices"]]);
  const pages = [{ key: "reports/weekly" }, { key: "teas/zhu" }];
  expect(all.map(({ inputs }) => inputs)).toEqual([pages, pages, undefined]);
  expect(sent({ ...asked({ title: "A" }), scope: " ", reads: "" })[0]).toEqual({ name: "t1", title: "A", goal: "A", after: [] });
});

test("only what someone typed is kept, and it stays when another way leads here", () => {
  const empty = begun(null);
  expect(typed(empty, empty)).toBe("");
  const mine = changed(empty, 0, { title: "Mine" });
  const words = typed(mine, empty);
  expect(isFor(words, empty, null)).toEqual(mine);
  // The page of an agent leads here with its name.
  expect(isFor("", begun("agents/writer"), "agents/writer").pieces[0]?.agent).toBe("agents/writer");
  expect(isFor(words, begun("agents/writer"), "agents/writer").pieces[0]).toMatchObject({ title: "Mine", agent: "agents/writer" });
  const other = typed(changed(isFor(words, begun("agents/writer"), "agents/writer"), 0, { agent: "agents/checker" }), empty);
  expect(isFor(other, begun("agents/writer"), "agents/writer").pieces[0]?.agent).toBe("agents/checker");
});

test("a task that is asked for again has all that the old one had", () => {
  const old = { title: "Old", goal: "Old", for: "agents/writer", scope: "prices-old", inputs: [{ key: "teas/zhu", version: 3 }], needs_yes: true };
  const again = begun(null, "sys/tasks/a", old);
  expect(sent(again)).toEqual([{ name: "t1", title: "Old", goal: "Old", after: [], for: "agents/writer", scope: "prices-old", inputs: [{ key: "teas/zhu" }], needs_yes: true }]);
  expect(again.pieces[0]?.text).toBe("");
  // The words of another form do not come between.
  expect(isFor(typed(changed(begun(null), 0, { title: "Mine" }), begun(null)), again, null)).toEqual(again);
});

test("one more task stands after the others, and each but the first can go", () => {
  const two = pieceAt(asked({ title: "A", agent: "agents/writer" }), 1);
  expect(two.pieces.map(({ title, begins }) => [title, begins])).toEqual([["A", "after"], ["", "after"]]);
  expect(without(two, 1).pieces).toHaveLength(1);
  expect(without(asked({ title: "A" }, { title: "B", begins: "with" }), 0).pieces.map(({ title }) => title)).toEqual(["B"]);
});
