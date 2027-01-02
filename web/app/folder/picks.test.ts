import { expect, test } from "vitest";

import type { Column, KindShown } from "../../client/shapes.ts";
import { plainly } from "../words.ts";
import { said, linkedIn, type Rows } from "./asked.ts";
import { butItself, isPicked, kindFor, narrowed, partsOfHeld, toggled } from "./picks.ts";

const column = (more: Partial<Column> = {}): Column => ({ name: "supplier", id: "supplier", called: "Supplier", kind: "page", ...more });
const kind = (key: string, to?: string) => ({ key, has: [{ id: "supplier", field: "supplier", name: "Supplier", type: "page", to }] }) as unknown as KindShown;

/// Scenario: web-kinds: A page is picked and not typed
test("a page and a person are picked, and nothing else is", () => {
  expect([column(), column({ kind: "who" }), column({ kind: "words" }), column({ kind: "many" })].map(isPicked)).toEqual([true, true, false, false]);
});

test("the list has the pages of the kind that the property names, unless two kinds say different things", () => {
  expect(kindFor([kind("types/variety", "types/supplier")], column())).toBe("types/supplier");
  expect(kindFor([kind("types/variety", "types/supplier")], column({ id: "about", name: "about" }))).toBeUndefined();
  expect(kindFor([kind("types/variety")], column())).toBeUndefined();
  expect(kindFor([kind("types/a", "types/supplier"), kind("types/b", "types/grower")], column())).toBeUndefined();
});

test("typing narrows the list by what the pages and people are called", () => {
  const all = ["Cooperativa Terrarossa", "Hillfoot Heritage", "Mill End Seeds", "Café Ána"].map((name) => ({ id: name, name }));
  const names = (words: string) => narrowed(all, words).map(({ name }) => name);
  expect(names("hill")).toEqual(["Hillfoot Heritage"]);
  expect(names("seeds mill")).toEqual(["Mill End Seeds"]);
  expect(names("ana")).toEqual(["Café Ána"]);
  expect(names(" ")).toHaveLength(4);
  expect(names("xyz")).toEqual([]);
});

test("several stand there as a list, and one alone as it always did", () => {
  expect(toggled(null, "people/ana")).toBe("people/ana");
  expect(toggled("people/ana", "people/ruta")).toEqual(["people/ana", "people/ruta"]);
  expect(toggled(["people/ana", "people/ruta"], "people/ana")).toBe("people/ruta");
  expect(toggled("people/ana", "people/ana")).toBeNull();
  expect([null, "a", ["a", "b"], { as_is: "x" }].map(partsOfHeld)).toEqual([[], ["a"], ["a", "b"], []]);
});

/// Scenario: web-kinds: No key on the screen
test("several people and pages are said by their names", () => {
  expect(said(["people/ana", "people/ruta"], "who")).toBe("Ana, Ruta");
  expect(said(["[[suppliers/mill-end-seeds]]", "[[x/y]]"], "page", { "suppliers/mill-end-seeds": "Mill End Seeds" })).toBe("Mill End Seeds, Y");
  expect(said(["a", "b"], "many")).toBe("a, b");
  const rows = { columns: [column()], groups: [{ rows: [{ fields: { supplier: ["[[a]]", "[[b]]"] } }] }] } as unknown as Rows;
  expect(linkedIn(rows)).toEqual(["a", "b"]);
});

test("a refusal says it without a key or a bracket", () => {
  expect(plainly("Supplier is a link to a page, such as [[farms/ito]]")).toBe("Supplier is a page: choose one from the list");
  expect(plainly("Who was there is a person or an agent, such as people/ana")).toBe("Who was there is a person or an agent: choose one from the list");
  expect(plainly("Until is a day, such as 2026-02-06")).toBe("Until is a day, such as 2026-02-06");
});

test("a page is never offered to itself", () => {
  const all = [{ id: "[[fairs]]" }, { id: "[[letter]]" }];
  expect(butItself(all, "letter")).toEqual([{ id: "[[fairs]]" }]);
  expect(butItself(all, undefined)).toEqual(all);
});
