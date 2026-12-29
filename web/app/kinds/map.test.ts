import { expect, test } from "vitest";

import type { KindShown } from "../../client/shapes.ts";
import { heightOf, linesOf, placesOf, WIDTH } from "./map.ts";

const kind = (name: string, own: Partial<KindShown> = {}): KindShown => ({ key: `types/${name}`, name, from: "factkeep", has: [], does: [], works: [], pages: 0, places: [], begins: `types/${name}/begins`, ...own });
const VARIETY = kind("variety", {
  at: [0, 0],
  has: [
    { id: "p-1", name: "Plant", field: "plant", type: "choice" },
    { id: "p-2", name: "Supplier", field: "supplier", type: "page", to: "types/supplier" },
  ],
  does: [{ id: "s-1", words: "Order again", on: true, stands: "counts", makes_task: true }],
});

// Scenario: web-kinds: Lines of the map
test("a line leads to the kind that a property names, and a dashed one to Task", () => {
  const all = [kind("task", { at: [290, 40] }), kind("supplier", { at: [0, 345] }), VARIETY];
  const lines = linesOf(all, placesOf(all));
  expect(lines.map(({ from, to, isTask }) => [from, to, isTask])).toEqual([["types/variety", "types/supplier", false], ["types/variety", "types/task", true]]);
  // It begins at the row of Supplier, the second one, and ends at the head of the other card.
  expect(lines[0]!.path.startsWith(`M${WIDTH} 79C`)).toBe(true);
  expect(lines[0]!.path.endsWith(` ${WIDTH} 366`)).toBe(true);
  expect(lines[1]!.path.endsWith(" 290 61")).toBe(true);
});

test("a line to nothing, to itself or from a sentence that is off is not drawn", () => {
  const all = [
    kind("task"),
    kind("a", { has: [{ id: "p-1", name: "Above", field: "above", type: "page", to: "types/a" }, { id: "p-2", name: "Lost", field: "lost", type: "page", to: "types/secret" }], does: [{ id: "s-1", words: "x", on: false, stands: "counts", makes_task: true }] }),
  ];
  expect(linesOf(all, placesOf(all))).toEqual([]);
});

// Scenario: web-kinds: Cards without a place
test("no card without a place covers another one", () => {
  const five = ["task", "project", "decision", "policy", "mandate"].map((name) => kind(name, { has: VARIETY.has }));
  const all = [...five, VARIETY, ...Array.from({ length: 12 }, (_, at) => kind(`k${at}`, { has: VARIETY.has.slice(at % 3) }))];
  const places = placesOf(all);
  const boxes = all.map((one) => ({ key: one.key, x: places.get(one.key)![0], y: places.get(one.key)![1], high: heightOf(one) }));
  for (const [at, one] of boxes.entries())
    for (const other of boxes.slice(at + 1)) {
      const isApart = one.x + WIDTH <= other.x || other.x + WIDTH <= one.x || one.y + one.high <= other.y || other.y + other.high <= one.y;
      expect(isApart, `${one.key} and ${other.key}`).toBe(true);
    }
  expect(places.get("types/variety")).toEqual([0, 0]);
});

// Scenario: web-kinds: One card is moved
test("a card that somebody moves leaves all others where they are, if it covers none", () => {
  const all = ["task", "a", "b", "c", "d", "e"].map((name) => kind(name, { has: VARIETY.has }));
  const before = placesOf(all);
  const moved = all.map((one) => (one.key === "types/a" ? { ...one, at: [900, 900] as [number, number] } : one));
  const after = placesOf(moved);
  expect(after.get("types/a")).toEqual([900, 900]);
  for (const { key } of all.filter(({ key }) => key !== "types/a")) expect(after.get(key), key).toEqual(before.get(key));
});
