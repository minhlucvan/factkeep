import type { JSONContent } from "@tiptap/core";
import { undo } from "@tiptap/pm/history";
import { EditorState } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { plugins } from "./keys.ts";
import { chosenParts, take as choose } from "./parts.ts";
import { schema, wordsOf } from "./schema.ts";
import { foundIn, suggesting, takeIn, wants, wordsAsked } from "./suggesting.ts";

const doc = (...words: string[]): JSONContent => ({ type: "doc", content: words.map((text) => ({ type: "paragraph", content: [{ type: "text", text }] })) });
const begin = (...words: string[]) => {
  let state = EditorState.create({ schema, doc: schema.nodeFromJSON(doc(...words)), plugins: [...plugins({ current: undefined }), suggesting()] });
  const run = (tr: typeof state.tr) => void (state = state.apply(tr));
  return { get state() { return state; }, run, words: () => state.doc.content.content.map(wordsOf).join(" ") };
};

test("an answer stands at the parts that it is about, wherever these are now", () => {
  const text = begin("One.", "Two.", "Three.", "Four.");
  text.run(wants(text.state, [{ thread: "t", words: "Two.\n\nThree.", hasAnswer: true }]));
  expect(foundIn(text.state)).toEqual([{ thread: "t", from: 1, to: 3, hasAnswer: true }]);
  text.run(text.state.tr.insert(0, schema.nodeFromJSON(doc("Zero.").content![0]!)));
  expect(foundIn(text.state)).toMatchObject([{ from: 2, to: 4 }]);
});

/// Scenario: keyboard: The words changed meanwhile
test("if the words changed, or stand there twice, nothing can be replaced", () => {
  const text = begin("One.", "Two.");
  text.run(wants(text.state, [{ thread: "t", words: "Two.", hasAnswer: true }]));
  text.run(text.state.tr.insertText("!", text.state.doc.content.size - 1));
  expect(foundIn(text.state)).toEqual([]);
  expect(takeIn("t", doc("New."), {})(text.state, text.run)).toBe(false);
  expect(text.words()).toBe("One. Two.!");
  const twice = begin("Two.", "Two.");
  twice.run(wants(twice.state, [{ thread: "t", words: "Two.", hasAnswer: true }]));
  expect(foundIn(twice.state)).toEqual([]);
});

/// Scenario: keyboard: An answer is taken
test("a taken answer replaces the parts in one step that can be taken back", () => {
  const text = begin("One.", "Two.", "Three.");
  text.run(wants(text.state, [{ thread: "t", words: "Two.\n\nThree.", hasAnswer: true }]));
  choose(1)(text.state, text.run);
  expect(takeIn("t", doc("Both."), {})(text.state, text.run)).toBe(true);
  expect(text.words()).toBe("One. Both.");
  expect(chosenParts(text.state)).toEqual({ from: 1, to: 2 });
  undo(text.state, text.run);
  expect(text.words()).toBe("One. Two. Three.");
});

test("an answer without words takes nothing away", () => {
  const text = begin("One.");
  text.run(wants(text.state, [{ thread: "t", words: "One.", hasAnswer: true }]));
  expect(takeIn("t", { type: "doc", content: [] }, {})(text.state, text.run)).toBe(false);
  expect(text.words()).toBe("One.");
});

test("what is asked about is the words of the selected parts", () => {
  const text = begin("One.", "Two.", "Three.");
  choose(0)(text.state, text.run);
  choose(1, true)(text.state, text.run);
  expect(wordsAsked(text.state)).toBe("One.\n\nTwo.");
});

test("nobody asks about a part without words, and one that came between them is not lost", () => {
  const text = begin("One.", "Two.");
  text.run(wants(text.state, [{ thread: "t", words: "One.\n\nTwo.", hasAnswer: true }]));
  expect(foundIn(text.state)).toHaveLength(1);
  text.run(text.state.tr.insert(text.state.doc.child(0).nodeSize, schema.nodes["horizontalRule"]!.create()));
  expect(foundIn(text.state)).toEqual([]);
  choose(1)(text.state, text.run);
  expect(wordsAsked(text.state)).toBe("");
});
