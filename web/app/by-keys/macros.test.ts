import { expect, test } from "vitest";

import type { Change } from "../keys.ts";
import { letterWrong, linesWith, macrosIn, MOST, played, put, wordsOf, type Doing, type Line } from "./macros.ts";

const stock: Change = { is: "set", name: "stock", called: "Stock", held: "40", words: "40" };
const move: Change = { is: "move", to: "archive", name: "Archive" };

/** Plays on a place that has these commands, and gives what was done and what is said. */
async function play(lines: readonly Line[], { has = ["yes", "down", "comment"], ends = Infinity, fails = false } = {}) {
  const did: string[] = [];
  const doing: Doing = {
    can: async (id) => has.includes(id),
    run: async (id) => void did.push(id),
    change: async (change) => {
      if (fails) throw new Error("no");
      did.push(wordsOf(change));
      return true;
    },
    open: async () => did.push("open") > 0,
    isEnded: () => did.length >= ends,
  };
  return { ...(await played(lines, doing)), did };
}

/// Scenario: keyboard: A yes in the middle
test("a macro stops before a yes and does nothing of what comes after it", async () => {
  const end = await play([stock, { does: "yes" }, { does: "down" }]);
  expect(end.did).toEqual(["Stock is 40"]);
  expect(end).toMatchObject({ done: 1, stopped: { at: { does: "yes" }, why: "yours" } });
});

/// Scenario: keyboard: Another place
test("a macro stops at a command that the place does not have", async () => {
  const end = await play([{ does: "down" }, { does: "later" }, stock]);
  expect(end.did).toEqual(["down"]);
  expect(end.stopped).toEqual({ at: { does: "later" }, why: "not here" });
});

test("a macro ends at words that only a person writes, at Escape, at a fault and after fifty lines", async () => {
  expect(await play([{ does: "comment" }, stock])).toMatchObject({ did: ["comment"], stopped: { at: { does: "comment" }, why: "words" } });
  expect((await play([stock, { does: "comment" }])).stopped, "as the last one it is no stop").toBeUndefined();
  expect(await play([stock, { does: "down" }], { ends: 1 })).toMatchObject({ done: 1, stopped: { why: "ended" } });
  expect(await play([stock, { does: "down" }], { fails: true })).toMatchObject({ done: 0, did: [], stopped: { why: "failed" } });
  const long = await play(Array.from({ length: MOST + 1 }, (): Line => ({ does: "down" })));
  expect(long).toMatchObject({ done: MOST, stopped: { why: "many" } });
});

test("what is recorded are commands and changes, and never what only opens a box", () => {
  const all = ["down", "move", "find", "record", "again"].reduce<readonly Line[]>((lines, does) => linesWith(lines, { does }), []);
  expect(all).toEqual([{ does: "down" }]);
  expect(linesWith(all, move)).toEqual([{ does: "down" }, move]);
  expect(linesWith([{ does: "down" }, move], { does: "undo" }), "what is taken back was not meant").toEqual([{ does: "down" }]);
  expect(linesWith([{ does: "yes" }, { does: "down" }], { does: "undo" })).toEqual([{ does: "down" }]);
  expect(linesWith([{ does: "down" }], { does: "undo" })).toEqual([{ does: "down" }]);
});

/// Scenario: keyboard: A letter that is taken
test("no macro has the letter that records or plays, nor that of another one", () => {
  const all = [{ letter: "a", lines: [stock] }, { lines: [move] }];
  expect(letterWrong("r", all, 1)).toMatch(/R records and Q plays the last one/);
  expect(letterWrong("Q", all, 1)).toMatch(/another letter/);
  expect(letterWrong("A", all, 1)).toMatch(/A has a macro/);
  expect(letterWrong("1", all, 1)).toMatch(/one letter/);
  expect([letterWrong("a", all, 0), letterWrong("b", all, 1), letterWrong("", all, 1)]).toEqual([undefined, undefined, undefined]);
});

test("the last one without a letter gives its place to a new one, and those with a letter stay", () => {
  const named = { letter: "a", lines: [stock] };
  expect(put([{ lines: [stock] }, named], { lines: [move] })).toEqual([named, { lines: [move] }]);
});

test("what the browser kept is read again, and anything else there is no macro", () => {
  const all = [{ letter: "a", lines: [stock, move, { does: "down" }, { opens: true }] }];
  expect(macrosIn(JSON.parse(JSON.stringify(all)))).toEqual(all);
  for (const wrong of [undefined, null, 1, {}, [1], [{ lines: [] }], [{ lines: [{ does: "nothing" }] }], [{ lines: [{ is: "set" }] }], [{ letter: "q", lines: [stock] }]]) expect(macrosIn(wrong), JSON.stringify(wrong)).toEqual([]);
});
