import { expect, test } from "vitest";

import type { ChangedPage, Held } from "../../client/shapes.ts";
import { changedInWords } from "./changed.ts";

const says = (values: [string, Held, Held][], own: Partial<ChangedPage> = {}) => changedInWords({ values: values.map(([name, was, now]) => ({ name, was, now })), more: 0, text: false, ...own });

test("what changed stands there with what it was", () => {
  expect(says([["price", "1.20", "1.50"]])).toBe("changed Price to 1.50, it was 1.20");
  expect(says([["next-order", null, "2026-02-06"]])).toBe("set Next order to 6 Feb 2026");
  expect(says([["price", "1.20", null]])).toBe("took Price away, it was 1.20");
  expect(says([["tags", ["a"], []]])).toBe("took Tags away, it was a");
  expect(says([["sold", "false", "true"]])).toBe("changed Sold to Yes, it was No");
  expect(says([["supplier", "[[suppliers/hill-farm]]", "[[suppliers/forest|the bees]]"]])).toBe("changed Supplier to the bees, it was Hill farm");
  expect(says([["raw", { as_is: "{a: 1}" }, ["x", "y"]]])).toBe("changed Raw to x, y, it was {a: 1}");
});

test("several values, others, and the text", () => {
  const two: [string, Held, Held][] = [["price", "1", "2"], ["left", null, "4"]];
  expect(says(two)).toBe("changed Price to 2, it was 1; set Left to 4");
  expect(says(two, { more: 3 })).toBe("changed Price to 2, it was 1; set Left to 4; and 3 more");
  expect(says(two, { more: 1, text: true })).toBe("changed Price to 2, it was 1; set Left to 4; and 1 more; changed the title or the text too");
  expect(says([], { text: true })).toBe("changed the title or the text");
});

test("a long value does not fill the line, and no letter is cut in two", () => {
  expect(says([["note", null, "😀".repeat(200)]])).toBe(`set Note to ${"😀".repeat(60)}…`);
  expect(says([["note", null, "a\n\n  b"]])).toBe("set Note to a b");
});
