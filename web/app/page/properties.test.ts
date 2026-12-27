import { expect, test } from "vitest";

import type { ChangedField, Column, Held, Page } from "../../client/shapes.ts";
import { freeName, guessed, olderIn, rowsIn, whyNoName } from "./properties.tsx";

const column = (name: string, own: Partial<Column> = {}): Column => ({ name, id: `p-${name}`, called: name, kind: "words", ...own });
const page = (values: Record<string, Held>, fields: ChangedField[] = []) => ({ properties: { list: Object.entries(values).map(([name, held]) => ({ name, held })), beside: [] }, look: {}, fields }) as unknown as Page;
const changed = (name: string): ChangedField => ({ name, was: "1", now: "2", by: { person: "people/ben" }, at: "" }) as ChangedField;
const seen = (...given: Parameters<typeof rowsIn>) => rowsIn(...given).rows.map(({ column, value }) => [column.name, value]);

test("what nobody described is told by its value", () => {
  const kind = (held: Held, isChoice = false) => guessed("x", held, isChoice).kind;
  expect(["Mild", "3.20", "-4", "2026-02-06", "true", "[[teas/zhu]]", ["a"], null, "4 cups", "2026-13-40"].map((held) => kind(held))).toEqual(["words", "number", "number", "date", "check", "page", "many", "words", "words", "words"]);
  expect(kind("Low", true)).toBe("choice");
});

test("a page shows its own properties, and then the empty ones of its folder", () => {
  const columns = [column("stock"), column("left"), column("price", { id: "field:price" }), column("icon")];
  // Another page has a price, and nobody said that this one should.
  expect(seen({ ...page({ left: "20", color: "red" }), look: { icon: "cup" } }, columns)).toEqual([["left", "20"], ["color", "red"], ["stock", null]]);
  expect(seen(page({}), [])).toEqual([]);
});

test("if the server says how a page looks, all else is a property, also with such a name", () => {
  const { properties, fields } = page({ cover: "Hard, 220 pages" }, [changed("icon"), changed("color")]);
  const { rows, apart } = rowsIn({ properties, fields, look: { icon: "book" } } as Page, [column("color")]);
  expect(rows.map(({ column }) => column.name)).toEqual(["cover", "color"]);
  // Another sign is seen above the title. A colour that is gone is said.
  expect(apart.map(({ name }) => name)).toEqual(["color"]);
});

test("a page with the older word of a property has that property, and not an empty one beside it", () => {
  const older = olderIn([{ id: "p-price", was: ["cost"] }, { id: "p-left" }, { id: "p-old", was: ["cost"], removed: true }]);
  expect(seen(page({ cost: "3" }), [column("price")], older)).toEqual([["price", "3"]]);
  expect(seen(page({ constructor: "3" }), [column("price")], older)).toEqual([["constructor", "3"], ["price", null]]);
});

test("a change stands beside its value, and one without a value stands apart", () => {
  const { rows, apart } = rowsIn({ ...page({ left: "2" }, [changed("left"), changed("gone"), changed("icon")]), look: { icon: "cup" } }, []);
  expect(rows.map(({ changed }) => changed?.name)).toEqual(["left"]);
  expect(apart.map(({ name }) => name)).toEqual(["gone"]);
});

test("a new property gets a name that is free", () => {
  const taken = [column("text"), column("best", { called: "Best before" })];
  expect([freeName("text", taken), freeName("date", taken), freeName("text", [...taken, column("Text 2")])]).toEqual(["Text 2", "Date", "Text 3"]);
  expect(["", "TEXT", "best before", "Best", "cover", "Shelf"].map((name) => whyNoName(name, taken) !== undefined)).toEqual([true, true, true, true, true, false]);
});
