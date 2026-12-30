import { expect, test } from "vitest";

import type { Thread } from "../../client/shapes.ts";
import { askFor, newWords, suggestionOf } from "./suggested.ts";

const thread = (text: string, said: Partial<Thread["said"][number]>[] = []): Thread =>
  ({ thread: "comments/1", about: 3, may_resolve: true, said: [{ key: "comments/1", version: 1, by: "ana", at: "2026-12-30T08:00:00Z", text }, ...said] }) as Thread;
const words = "Red Kuri is sweet.\n\nOne\nTwo\n\n> quoted";

test("what was asked, and about which parts, can be read from the thread", () => {
  const text = askFor("Shorter, please", words);
  expect(text.startsWith("Shorter, please\n\n")).toBe(true);
  expect(suggestionOf(thread(text))).toMatchObject({ thread: "comments/1", wish: "Shorter, please", words });
  // The server takes away what stands at the ends.
  expect(suggestionOf(thread(askFor("Shorter", "a  \n\nb \n").trim()))?.words).toBe("a\n\nb");
});

test("another comment is none, also if it quotes something", () => {
  expect(suggestionOf(thread("Is this right?\n\n> Red Kuri"))).toBeUndefined();
});

test("the last answer counts, and no words between people", () => {
  const doc = { type: "doc", content: [] };
  const one = suggestionOf(thread(askFor("Shorter", words), [{ key: "a", is_answer: true, doc }, { key: "b", is_answer: true, doc }, { key: "c", text: "Nice" }]));
  expect(one?.answer?.key).toBe("b");
  expect(suggestionOf(thread(askFor("Shorter", words), [{ key: "c", text: "Nice" }]))?.answer).toBeUndefined();
});

test("new words are marked, and the others are not", () => {
  const now = "Red Kuri is very sweet and small.";
  expect(newWords("Red Kuri is sweet.", now).map(([from, to]) => now.slice(from, to))).toEqual(["very", "and small"]);
  expect(newWords("One two", "One two")).toEqual([]);
  expect(newWords("", "All new")).toEqual([[0, 7]]);
});
