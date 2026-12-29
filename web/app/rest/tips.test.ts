import { expect, test } from "vitest";

import type { Tip, TipLine } from "../../client/shapes.ts";
import { partsOf, tipIn } from "../tip-words.tsx";
import { getsIt, scopesOf } from "./tips.ts";

const tip: Tip = { title: "Two bills", when: "Two bills differ", do: "Ask which one counts", why: "The newer one is often a copy", ends_if: "They agree" };
const line = (own: Partial<TipLine>): TipLine => ({ key: "prices/tips/ask", version: 1, reach: "shadow", helped: 0, judged: 0, tip, used_by: [], newer: null, ...own });

test("a tip says who gets it, and why nobody does", () => {
  expect(getsIt(line({ reach: "proven" }))).toEqual({ label: "Every agent gets it", tone: "green", more: "" });
  expect(getsIt(line({ by: "agents/writer" }))).toEqual({ label: "Only its writer gets it", tone: "yellow", more: "Until a person says yes, only writer gets it." });
  expect(getsIt(line({})).more).toBe("Until a person says yes, only its writer gets it.");
  expect(getsIt(line({ reach: "retired", why: "a person refused version 1" }))).toEqual({ label: "Nobody gets it", tone: "grey", more: "A person refused version 1." });
});

test("its parts stand in one order, and a newer one says which are others", () => {
  expect(partsOf(tip).map(({ name }) => name)).toEqual(["When", "Do", "Why", "It ends if"]);
  const newer = { ...tip, do: "Ask twice", not_when: "There is one bill" };
  expect(partsOf(newer, tip).filter(({ isOther }) => isOther)).toEqual([
    { name: "Do", words: "Ask twice", isOther: true },
    { name: "Not when", words: "There is one bill", isOther: true },
  ]);
  // What was taken out is a change too.
  expect(partsOf(tip, newer)).toContainEqual({ name: "Not when", words: null, isOther: true });
});

test("the choice of places keeps the one that is chosen, also with no tip left in it", () => {
  expect(scopesOf({ prices: 2, "prices/old": 1 }, "")).toEqual([{ id: "", name: "Everywhere" }, { id: "prices", name: "Prices", says: "2" }, { id: "prices/old", name: "Prices / Old", says: "1" }]);
  expect(scopesOf({ prices: 2 }, "teas")).toContainEqual({ id: "teas", name: "Teas", says: "0" });
  expect(scopesOf({ prices: 2 }, "constructor")).toContainEqual({ id: "constructor", name: "Constructor", says: "0" });
});

test("a tip is read from what is stored, and anything else is none", () => {
  expect(tipIn({ fact: { value: { _tip: tip } } })).toEqual(tip);
  expect(tipIn({ value: { _tip: tip } })).toEqual(tip);
  for (const other of [null, "words", { value: "words" }, { value: { _tip: "words" } }, { value: { _tip: { title: "Only this" } } }, { value: { _tip: { ...tip, more: "A part that nobody would see" } } }, { value: { _tip: { ...tip, why: { a: 1 } } } }]) expect(tipIn(other)).toBeUndefined();
});
