import { expect, test } from "vitest";

import type { Doc, Thread } from "../../client/shapes.ts";
import { offered } from "../at-names.tsx";
import { apartIn, mentionsIn, rangesOf, sorted } from "../threads.ts";

const WHO = ["people/tom", "agents/stock", "agents/tom", "agents/price-check"];

/// Scenario: web-pages: To name somebody asks them
test("the words name whom they ask, a person before an agent of the same name, and each once", () => {
  expect(mentionsIn("@stock how many? @Stock, @tom", WHO)).toEqual(["agents/stock", "people/tom"]);
  expect(mentionsIn("(@price-check) and mail@stock or @nobody", WHO)).toEqual(["agents/price-check"]);
  expect(mentionsIn("@tom", WHO, new Map([["tom", "agents/tom"]])), "whoever was chosen in the menu").toEqual(["agents/tom"]);
});

test("a name in the words has a look of its own, and nothing else changes", () => {
  expect(apartIn("Hi @Tom, 3 @ 5 and @nobody", ["people/tom"])).toEqual([{ text: "Hi " }, { text: "@Tom", isName: true }, { text: ", 3 @ 5 and @nobody" }]);
});

const thread = (key: string, quote?: string): Thread => ({ thread: key, about: 1, ...(quote && { at: { passage: { quote } } }), said: [], may_resolve: true });
const parts: Doc[] = [{ type: "paragraph", content: [{ type: "text", text: "Splits after " }, { type: "text", text: "heavy rain", marks: [{ type: "bold" }] }] }, { type: "paragraph", content: [{ type: "text", text: "Pick early." }] }] as Doc[];

/// Scenario: web-pages: A thread on marked words
test("a thread on words stands at them, and below the title if they are gone from the text", () => {
  const { page, words } = sorted([thread("a"), thread("b", "after heavy rain"), thread("c", "in the wind"), thread("d", "rain Pick")], parts);
  expect(page.map((one) => one.thread)).toEqual(["a", "c", "d"]);
  expect(words.map((one) => one.thread)).toEqual(["b"]);
});

test("words are found across what is bold, and what stands before them tells equal ones apart", () => {
  const texts = ["one rain, ", "two ", "rain"];
  expect(rangesOf(texts, { quote: "two rain" })).toEqual({ from: [1, 0], to: [2, 4] });
  expect(rangesOf(texts, { quote: "rain", before: "one " })).toEqual({ from: [0, 4], to: [0, 8] });
  expect(rangesOf(texts, { quote: "rain", before: "two " })).toEqual({ from: [2, 0], to: [2, 4] });
  expect(rangesOf(texts, { quote: "snow" })).toBeUndefined();
});

test("an @ that begins a word lists whom one can name, by what was typed behind it", () => {
  expect(offered("Is it @", WHO)).toEqual(WHO);
  expect(offered("Is it @PR", WHO)).toEqual(["agents/price-check"]);
  expect([offered("me@", WHO), offered("3 @ 5", WHO), offered("@nobody", WHO)]).toEqual([[], [], []]);
});
