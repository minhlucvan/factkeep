import { expect, test } from "vitest";

import type { ChangedField, Column, Held, Page } from "../../client/shapes.ts";
import { calledIn } from "../folder/index.tsx";
import { freeName, whyNoName } from "./naming.ts";
import { guessed, leadsIn, olderIn, rowsIn, withNew } from "./properties.tsx";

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

test("a page that says its kind itself has no line for it, and another word with that name stays", () => {
  const kind = { key: "types/variety", name: "Variety", own: true };
  expect(seen({ ...page({ type: "variety", stock: "20" }), kind }, [])).toEqual([["stock", "20"]]);
  expect(seen({ ...page({ type: "bush" }), kind: { ...kind, own: false } }, [])).toEqual([["type", "bush"]]);
});

test("if the server says how a page looks, all else is a property, also with such a name", () => {
  const { properties, fields } = page({ cover: "Hard, 220 pages" }, [changed("icon"), changed("color")]);
  const { rows, apart } = rowsIn({ properties, fields, look: { icon: "book" } } as Page, [column("color")]);
  expect(rows.map(({ column }) => column.name)).toEqual(["cover", "color"]);
  // Another sign is seen above the title. A colour that is gone is said.
  expect(apart.map(({ name }) => name)).toEqual(["color"]);
});

test("a new property is there with its kind until the folder knows it", () => {
  const left: Column = { name: "Left", id: "Left", called: "Left", kind: "number" };
  const kinds = (columns: Column[], values: Record<string, Held> = {}) => rowsIn(page(values), columns).rows.map(({ column }) => [column.name, column.kind, column.id]);
  expect(kinds(withNew([column("price")], [left]))).toEqual([["Left", "number", "Left"], ["price", "words", "p-price"]]);
  // It has its first value, and nobody told the folder yet what it is.
  expect(kinds(withNew([column("Left", { id: "field:Left" })], [left]), { Left: "20" })).toEqual([["Left", "number", "Left"]]);
  // The folder knows it.
  expect(kinds(withNew([column("Left", { kind: "number" })], [left]), { Left: "20" })).toEqual([["Left", "number", "p-Left"]]);
  // The page heard of it before its folder. A second, empty row would take the keyboard and be gone.
  const heard = page({ Left: "20" });
  Object.assign(heard.properties.list[0]!, { has: { id: "p-Left", name: "Left", type: "number" } });
  expect(rowsIn(heard, withNew([column("Left", { id: "field:Left" })], [left])).rows.map(({ value }) => value)).toEqual(["20"]);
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

test("a value leads to its page or out of the app, and anything else leads nowhere", () => {
  const links = { "[[Hill]]": { to: "suppliers/hill", title: "Hill Farm", opens: true, heading: null }, "[[None]]": { to: null, many: 0 } };
  expect(leadsIn("[[Hill]]", links)).toEqual([{ name: "Hill Farm", to: "/pages/suppliers/hill", isOutside: false }]);
  expect(leadsIn(["https://a.example/x", "[[Hill]]"], links).map(({ isOutside }) => isOutside)).toEqual([true, false]);
  for (const words of [null, "340", "[[None]]", "[[constructor]]", "javascript:alert(1)", "https://a.example and more", { as_is: "https://a.example" }]) expect(leadsIn(words, links)).toEqual([]);
});

test("two names that look the same are as they are written where both stand, and nowhere else", () => {
  const columns = [column("stock_g"), column("stock-g")].map((one) => ({ ...one, id: `field:${one.name}` }));
  const called = (values: Record<string, Held>) => rowsIn(page(values), columns).rows.map(({ column }) => calledIn(column));
  expect(called({ stock_g: "1" })).toEqual(["Stock g"]);
  expect(called({ stock_g: "1", "stock-g": "2" })).toEqual(["stock_g", "stock-g"]);
  expect(called({ stock_g: "1", "stock-g": "2" })).toEqual(rowsIn(page({ stock_g: "1", "stock-g": "2" }), []).rows.map(({ column }) => calledIn(column)));
});
