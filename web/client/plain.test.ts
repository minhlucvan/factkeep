import { expect, test } from "vitest";

import { hiddenIn, plain, plainly } from "./plain.ts";

test("letters that turn the direction are marks, and languages and emoji stay whole", () => {
  expect(plain("\u202Eexe.txt")).toBe("\uFFFDexe.txt");
  expect(plain("a\u200Bb\u{E0041}")).toBe("a\uFFFDb\uFFFD\uFFFD");
  for (const fine of ["👩‍🌾", "❤️", "1️⃣", "می‌خواهم", "Zoë"]) expect(plain(fine)).toBe(fine);
  expect(plain("a\uFE0F")).toBe("a\uFFFD");
});

test("every text in an answer is one of these, at any depth", () => {
  expect(plainly({ places: [{ title: "\u202Ea", below: 1, page: null }], "\u202Eb": true })).toEqual({
    places: [{ title: "\uFFFDa", below: 1, page: null }],
    "\uFFFDb": true,
  });
});

test("where they are in a text that goes back as it came", () => {
  expect(hiddenIn("a\u200Bb\u202E")).toEqual([
    { from: 1, to: 2 },
    { from: 3, to: 4 },
  ]);
  expect(hiddenIn("Zoë ❤️")).toEqual([]);
});
