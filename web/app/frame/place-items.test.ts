import { expect, test } from "vitest";

import { addressIn, footOf, movedSays, placeItems, targetsFor, type OnePlace, type WhatFor } from "./place-items.ts";

const now = Date.parse("2026-12-29T10:00:00Z");
const page = { writes: true, trashed: false, by: { person: "people/ana" }, at: "2026-12-29T09:26:00Z", from_file: null };
const what = (more: Partial<WhatFor> = {}): WhatFor => ({ role: "work", isKept: false, page, can: { tab: true, beside: true }, now, ...more });
const krim: OnePlace = { key: "varieties/black-krim", name: "Black Krim", isFolder: false };
const names = (one: OnePlace, more?: Partial<WhatFor>) => placeItems(one, what(more)).map(({ items }) => items.map(({ name }) => name));

/// Scenario: web-frame: One menu for a page everywhere
test("a page has the menu of the design, in its order", () => {
  expect(names(krim)).toEqual([["Add to favourites", "Open in a new tab", "Open beside"], ["Rename", "Move to", "Duplicate", "Copy link"], ["Move to the trash"]]);
  expect(names(krim, { isKept: true })[0]![0]).toBe("Remove from favourites");
  const trash = placeItems(krim, what()).at(-1)!.items[0]!;
  expect(trash.isBad).toBe(true);
});

/// Scenario: web-frame: A folder has the menu too
test("a folder without a text can be renamed, moved and thrown away", () => {
  expect(names({ ...krim, isFolder: true }, { page: undefined })).toEqual([["Add to favourites", "Open in a new tab", "Open beside"], ["Rename", "Move to", "Copy link"], ["Move to the trash"]]);
});

/// Scenario: web-frame: Someone who only reads
test("whoever may not write is offered nothing that would be refused, and reads why", () => {
  const few = [["Add to favourites", "Open in a new tab", "Open beside"], ["Copy link"]];
  expect(names(krim, { role: "read" })).toEqual(few);
  expect(names(krim, { page: { ...page, writes: false } })).toEqual(few);
  expect(footOf(krim, what({ role: "read" }))).toBe("You can read here, but not change it");
  expect(footOf(krim, what({ page: { ...page, writes: false } }))).toBe("You can read this page, but not change it");
});

test("what Factkeep has in a place stays there, and a mandate is changed on its page", () => {
  expect(names({ ...krim, key: "handbook", isFixed: true }).flat()).not.toContain("Move to the trash");
  expect(names({ ...krim, isMandate: true }).flat()).toEqual(["Add to favourites", "Open in a new tab", "Open beside", "Copy link"]);
});

test("the last line says who changed it, and that an agent is one", () => {
  expect(footOf(krim, what())).toBe("Changed last by Ana, 34 min ago");
  expect(footOf(krim, what({ page: { ...page, by: { agent: "agents/reporter" } } }))).toBe("Changed last by reporter (agent), 34 min ago");
});

test("a page that came from a file says that the file goes too", () => {
  const items = placeItems(krim, what({ page: { ...page, from_file: { path: "notes/krim.md" } } as never }));
  expect(items.at(-1)!.items[0]!.says).toBe("Its file notes/krim.md goes to the trash of that computer too");
});

/// Scenario: web-frame: A page moves to another place
test("a page can go to every first place but its own, and not into itself", () => {
  const first = [{ key: "varieties", name: "Varieties" }, { key: "trials", name: "Trials" }, { key: "agents", name: "Agents" }];
  expect(targetsFor("varieties/black-krim", first).map(({ name }) => name)).toEqual(["Spaces, on its own", "Trials"]);
  expect(targetsFor("varieties", first).map(({ name }) => name)).toEqual(["Trials"]);
  expect(addressIn("trials", "varieties/black-krim", 1)).toBe("trials/black-krim");
  expect(addressIn("", "varieties/black-krim", 3)).toBe("black-krim-3");
});

/// Scenario: page-places: What names the old place is told
test("a person hears what a move changed for agents, and nothing else", () => {
  const moved = { moved: [], needs_yes: [] };
  expect(movedSays("Teas", moved)).toBe("Teas is moved. All links still work.");
  expect(movedSays("Teas", { ...moved, needs_yes: ["a"], mandates_new: ["mandates/shop-prices"], tasks: ["sys/tasks/1", "sys/tasks/2"] })).toBe("Teas is moved. All links still work. 1 page there needs a new yes. The mandate Shop prices now works there too. 2 open tasks still name the old place.");
  expect(movedSays("Teas", { ...moved, mandates_gone: ["mandates/a", "mandates/b"], stayed: ["teas/new"] })).toBe("Teas is moved. All links still work. 2 mandates no longer cover it. 1 new page came meanwhile and stayed in the old place.");
});
