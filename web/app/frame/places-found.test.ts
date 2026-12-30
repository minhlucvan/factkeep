import { expect, test } from "vitest";

import { addressOf } from "./places.tsx";

test("what was found in a file leads to its place in there, and a page leads to the page", () => {
  expect(addressOf("sales/may", { opens: false, place: { at: "'Year''s sum'!A1" } })).toBe("/w/sales/may?at=%27Year%27%27s+sum%27%21A1");
  expect(addressOf("shop", { opens: false, place: { path: "plans/week.docx", at: "paragraph 2" } })).toBe("/w/shop?path=plans%2Fweek.docx&at=paragraph+2");
  expect(addressOf("shop", { opens: false })).toBe("/w/shop");
  expect(addressOf("teas/zhu", { opens: true, place: { at: "line 4" } })).toBe("/pages/teas/zhu");
});
