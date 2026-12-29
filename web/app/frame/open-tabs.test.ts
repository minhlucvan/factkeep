import { expect, test } from "vitest";

import { added, closed, named, NONE, readKept, recentPages, visited } from "./open-tabs.ts";

const names = ({ all, at }: typeof NONE) => all.map(({ to }, own) => (own === at ? `[${to}]` : to));

/// Scenario: web-frame: Several pages stay open
test("a way leads on in the tab that is read, and another tab stays as it is", () => {
  const one = visited(NONE, "/today");
  expect(names(visited(one, "/graph"))).toEqual(["[/graph]"]);
  const two = added(one, "/pages/a", "A");
  expect(names(two)).toEqual(["[/today]", "/pages/a"]);
  expect(names(visited(two, "/pages/a"))).toEqual(["/today", "[/pages/a]"]);
  expect(names(visited(two, "/pages/b"))).toEqual(["[/pages/b]", "/pages/a"]);
  expect(added(two, "/pages/a", "A")).toBe(two);
});

/// Scenario: web-frame: A tab closes
test("the one that is read leads to its neighbour, and any other just goes", () => {
  const three = added(added(visited(NONE, "/a"), "/b", "B"), "/c", "C");
  expect(names(closed(three, "/b").tabs)).toEqual(["[/a]", "/c"]);
  expect(closed(three, "/b").to).toBeUndefined();
  expect(closed(three, "/a").to).toBe("/b");
  expect(closed(visited(three, "/c"), "/c").to).toBe("/b");
  expect(closed(visited(NONE, "/a"), "/a").tabs.all).toHaveLength(1);
});

/// Scenario: web-frame: Recent pages
test("Find knows the last pages, each once and not the one that is read", () => {
  let now = NONE;
  for (const at of ["a", "b", "a", "c", "d", "e", "f"]) now = named(visited(now, `/pages/${at}`), `/pages/${at}`, at.toUpperCase());
  now = named(visited(now, "/today"), "/today", "Today");
  now = visited(now, "/pages/f");
  expect(recentPages(now).map(({ name }) => name)).toEqual(["E", "D", "C", "A", "B"]);
});

/// Scenario: web-frame: Go on where one was
test("a page that was looked at in several ways is one page, as it was seen last", () => {
  let now = visited(NONE, "/pages/varieties");
  for (const at of ["", "?view=board", "?beside=varieties%2Fkrim", "?view=table"]) now = named(visited(now, `/pages/varieties${at}`), `/pages/varieties${at}`, "Varieties");
  expect(recentPages(now)).toEqual([]);
  now = named(visited(now, "/today"), "/today", "Today");
  expect(recentPages(now)).toEqual([{ to: "/pages/varieties?view=table", name: "Varieties" }]);
  // What an older version of the app kept is one page too.
  const kept = { ...now, recent: [{ to: "/pages/a?view=x", name: "A" }, { to: "/pages/a", name: "A" }, { to: "/pages/b", name: "B" }] };
  expect(recentPages(kept).map(({ to }) => to)).toEqual(["/pages/a?view=x", "/pages/b"]);
});

/// Scenario: web-frame: The tabs are there after a reload
test("what the browser kept is read again, and anything else is as if nothing was kept", () => {
  const two = added(visited(NONE, "/a"), "/b", "B");
  expect(readKept(JSON.parse(JSON.stringify(two)))).toEqual(two);
  for (const bad of [undefined, null, 3, {}, { all: [{ to: 3 }], at: 0, recent: [] }, { all: [{ to: "https://else.example", name: "" }], at: 0, recent: [] }]) expect(readKept(bad)).toBe(NONE);
});
