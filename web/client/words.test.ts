import { expect, test } from "vitest";

import { Words } from "./words.ts";

test("typed words stay with their page and box, and only a real word counts", () => {
  const words = new Words();
  let told = 0;
  words.watch("tea", "question", () => told++);
  words.type("tea", "question", "Is this");
  words.type("milk", "question", "  ");
  expect([words.at("tea", "question"), words.at("tea", "comment"), words.at("milk", "question")]).toEqual(["Is this", "", "  "]);
  expect([told, words.isEmpty]).toEqual([1, false]);
  words.type("tea", "question", "");
  expect(words.isEmpty).toBe(true);
  words.type("tea", "question", "again");
  words.forget();
  expect([words.at("tea", "question"), words.isEmpty, told]).toEqual(["", true, 4]);
});
