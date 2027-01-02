import { expect, test } from "vitest";

import type { Doc } from "../../client/shapes.ts";
import { tabIn, tabOf, tabsOf, textOf, withTab } from "./tabs.tsx";

const words = (text: string): Doc[] => [{ type: "text", text }];
const p = (text: string): Doc => ({ type: "paragraph", content: words(text) });
const h = (text: string, tab = false): Doc => ({ type: "heading", attrs: { level: 2, ...(tab && { tab: true }) }, content: words(text) });
const PARTS = [p("About it."), h("Sowing"), h("Lots", true), p("One."), h("Sowing"), h("Tests", true), p("Two.")];

/// Scenario: web-pages: A page with two tabs
test("whoever only reads sees the text of one tab, without its heading", () => {
  expect(tabsOf(PARTS)).toEqual(["Lots", "Tests"]);
  expect(textOf(PARTS, 0)).toEqual(PARTS.slice(0, 2));
  expect(textOf(PARTS, 1)).toEqual(PARTS.slice(3, 5));
  expect(textOf(PARTS, 2)).toEqual(PARTS.slice(6));
  // A link to a tab that is gone leads to the last one.
  expect(textOf(PARTS, 9)).toEqual(PARTS.slice(6));
  expect(textOf([p("a")], 3)).toEqual([p("a")]);
});

test("the address says which tab, and the first one needs no word", () => {
  expect(tabIn(new URLSearchParams("tab=2&view=Board"))).toEqual({ tab: 2, rest: new URLSearchParams("view=Board") });
  for (const wrong of ["", "tab=", "tab=-1", "tab=x", "tab=1.5"]) expect(tabIn(new URLSearchParams(wrong)).tab).toBe(0);
  const place = { path: "/pages/varieties/black-krim", query: new URLSearchParams("view=Board&beside=a") };
  expect(withTab(place, 2)).toBe("/pages/varieties/black-krim?view=Board&beside=a&tab=2");
  expect(withTab({ ...place, query: new URLSearchParams("tab=2") }, 0)).toBe("/pages/varieties/black-krim");
});

test("a heading says in which tab it stands, also the second with the same words", () => {
  expect(tabOf(PARTS, "Sowing", 0)).toBe(0);
  expect(tabOf(PARTS, "Sowing", 1)).toBe(1);
  expect(tabOf(PARTS, "Tests", 0)).toBe(2);
  expect(tabOf(PARTS, "Nowhere", 0)).toBeUndefined();
});
