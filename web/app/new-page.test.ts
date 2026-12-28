import { expect, test } from "vitest";

import { entriesFor, placeFor } from "./new-page.tsx";

test("a new page lies in the place that is read, and not in one that has its own way to grow", () => {
  expect(placeFor("shop/prices/coffee")).toBe("shop");
  expect(["handbook/release", "skills/reading", "policies/refunds", "agents/planner", "sys/runs/a", null].map(placeFor)).toEqual(["", "", "", "", "", ""]);
});

// Scenario: web-pages: The menu for a new page
test("the menu has the entries of the design, in its order, but no place for files, and no work without a page that it can follow", () => {
  const names = (hasWays: boolean) => entriesFor("New in Shop", hasWays).map(({ name, items }) => [name, items.map((item) => item.name)]);
  const templates = ["From a template", ["Decision", "How we do it", "Meeting notes"]];
  expect(names(true)).toEqual([["New in Shop", ["Empty page", "Start work", "Collection"]], templates]);
  expect(names(false)).toEqual([["New in Shop", ["Empty page", "Collection"]], templates]);
});
