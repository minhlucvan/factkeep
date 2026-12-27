import { expect, test } from "vitest";

import { aimOf, isSameHeading } from "./aim.ts";

test("an address names a place in the page, and no address breaks it", () => {
  expect(aimOf("#When%20to%20pick")).toBe("When to pick");
  expect(aimOf("#sys/questions/a-1")).toBe("sys/questions/a-1");
  expect(aimOf("")).toBeUndefined();
  expect(aimOf("#")).toBeUndefined();
  // This is no sign that can be read, so it stands for itself.
  expect(aimOf("#%")).toBe("%");
  expect(aimOf("#__proto__")).toBe("__proto__");
});

test("a heading is found by its words, as other programs write them", () => {
  expect(isSameHeading("When to pick", "when-to-pick")).toBe(true);
  expect(isSameHeading("Grün & weiß", "grün-weiß")).toBe(true);
  expect(isSameHeading("When to pick", "When")).toBe(false);
  expect(isSameHeading("???", "!")).toBe(false);
});
