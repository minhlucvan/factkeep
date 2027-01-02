import { expect, test } from "vitest";

import type { Column, RowGroup, TaskLine } from "../../client/shapes.ts";
import type { View } from "../../views/view.ts";
import { placeIn } from "../questions.ts";
import { apart, calledIn, addressOf, countOf, columnsIn, freeName, groupers, inWords, isBare, isCollection, monthOf, pillsOf, readView, said, sorted, tickWords, viewsOf, whereIs, whyQuiet, withLayout, withPills, withRare, type Rows } from "./asked.ts";
import { byOwnPage } from "./work-in.ts";

const column = (name: string, kind: Column["kind"], own: Partial<Column> = {}): Column => ({ name, id: `p-${name}`, called: name, kind, ...own });
const COLUMNS = [column("kind", "choice", { values: ["black", "green"], choices: [{ id: "c-1", word: "green" }] }), column("stock-left", "number"), column("tested", "date"), column("note", "words", { empty: true })];
const ICON = column("icon", "words");
const ALL: View = { id: "v-1", name: "All", layout: "table" };
const BOARD: View = { id: "v-2", name: "By kind", layout: "board", by: "p-kind" };
const rows = (views: View[], view = ALL): Rows => ({ groups: [], many: 0, month: null, all: 0, total: 0, columns: COLUMNS, saw: null, view, collection: { format: 2, properties: [], views }, writes: true, upto: 1, complete: true });

test("a folder without a saved view has the one that the server shows", () => {
  expect(viewsOf(rows([]))).toEqual([ALL]);
  expect(viewsOf(rows([BOARD, ALL]))).toEqual([BOARD, ALL]);
});

test("two properties that would look the same are called as they are written", () => {
  const all = apart([column("stock_g", "number"), column("stock-g", "number"), column("stock_left", "number"), column("Kind", "words"), column("sort", "words", { called: "kind" })]);
  expect(all.map(calledIn)).toEqual(["stock_g", "stock-g", "Stock left", "Kind", "sort"]);
  expect(all.map(({ name }) => name)).toEqual(["stock_g", "stock-g", "stock_left", "Kind", "sort"]);
});

test("the address says which view, and what a person changed in it", () => {
  const views = [ALL, BOARD];
  expect(addressOf("teas", views, ALL, ALL)).toBe("/pages/teas");
  expect(addressOf("teas", views, BOARD, BOARD)).toBe("/pages/teas?view=v-2");
  const mine: View = { ...ALL, sort: [{ property: "p-tested", down: true }], only: { all: [{ property: "p-kind", test: "is", choice: "c-1" }] } };
  const address = new URL(addressOf("teas", views, ALL, mine), "http://a.b");
  expect(placeIn(address.pathname, address.searchParams)).toBe("teas");
  expect(readView(address.searchParams, views)).toEqual({ view: mine, saved: ALL, isChanged: true });
  expect(readView(new URLSearchParams("in=teas"), views)).toEqual({ view: ALL, saved: ALL, isChanged: false });
});

test("an address from before names a view by its name, and one without an id too", () => {
  expect(readView(new URLSearchParams("view=By+kind"), [ALL, BOARD])).toEqual({ view: BOARD, saved: BOARD, isChanged: false });
  const old = { ...BOARD, id: "" };
  expect(addressOf("teas", [ALL, old], old, old)).toBe("/pages/teas?view=By+kind");
  expect(readView(new URLSearchParams("view=By+kind"), [ALL, old])).toEqual({ view: old, saved: old, isChanged: false });
  expect(readView(new URLSearchParams("view=gone"), [ALL])).toHaveProperty("problem");
});

test("a view that was just changed is found, also when the server gives it its first id meanwhile", () => {
  const changed = { id: "", at: 0 };
  expect(whereIs(changed, [{ ...ALL, id: "" }])).toBe(0);
  expect(whereIs(changed, [ALL, BOARD])).toBe(0);
  expect(whereIs({ id: "v-2", at: 0 }, [ALL, BOARD])).toBe(1);
});

test("a folder stands at its own address too", () => {
  expect(placeIn("/pages/teas/old", new URLSearchParams())).toBe("teas/old");
  expect(placeIn("/pages", new URLSearchParams())).toBeNull();
});

test("the columns: hidden ones and empty ones are away, and the order of the view counts", () => {
  const names = (view: Partial<View>, asked: string[] = []) => columnsIn(COLUMNS, { ...ALL, ...view }, new Set(asked)).map(({ name }) => name);
  expect(names({})).toEqual(["kind", "stock-left", "tested"]);
  expect(names({}, ["p-note"])).toEqual(["kind", "stock-left", "tested", "note"]);
  expect(columnsIn([ICON], ALL, new Set()), "the server sends it only when it is no sign").toEqual([ICON]);
  expect(names({ hide: ["p-kind", "field:tested"] })).toEqual(["stock-left"]);
  expect(names({ order: ["p-tested"] })).toEqual(["tested", "kind", "stock-left"]);
});

test("a condition in words", () => {
  expect(inWords({ property: "p-kind", test: "is", choice: "c-1" }, COLUMNS)).toBe("Kind is green");
  expect(inWords({ property: "p-stock-left", test: "over", value: "100" }, COLUMNS)).toBe("Stock left is more than 100");
  expect(inWords({ property: "p-tested", test: "under", value: "2026-02-06" }, COLUMNS)).toBe("Tested is before 6 Feb 2026");
  expect(inWords({ property: "p-note", test: "empty" }, COLUMNS)).toBe("Note is empty");
  expect(inWords({ any: [{ property: "p-kind", test: "is", value: "black" }, { not: { property: "p-note", test: "filled" } }] }, COLUMNS)).toBe("Kind is black or not (Note has a value)");
  expect(inWords({ property: "p-gone", test: "is", value: "x" }, COLUMNS)).toBe("p-gone is x");
});

test("conditions one by one, and back into the view", () => {
  const [one, two] = [{ property: "p-kind", test: "is", value: "black" } as const, { any: [{ property: "p-note", test: "empty" } as const] }];
  expect(pillsOf(undefined)).toEqual([]);
  expect(pillsOf({ all: [one, two] })).toEqual([one, two]);
  expect(pillsOf(two)).toEqual([two]);
  expect(withPills({ ...ALL, only: one }, [])).toEqual(ALL);
  expect(withPills(ALL, [one])).toEqual({ ...ALL, only: { all: [one] } });
});

test("one property sorts, and once more turns it around", () => {
  const up = sorted(ALL, "p-tested");
  expect(up.sort).toEqual([{ property: "p-tested" }]);
  expect(sorted(up, "p-tested").sort).toEqual([{ property: "p-tested", down: true }]);
  expect(sorted(sorted(up, "p-tested"), "p-tested").sort).toEqual([{ property: "p-tested" }]);
  expect(sorted(up, undefined).sort).toEqual([{}]);
});

test("a board takes a property with a few values, and a calendar one with days", () => {
  expect(withLayout(ALL, "board", COLUMNS)).toEqual({ ...ALL, layout: "board", by: "p-kind" });
  expect(withLayout(BOARD, "calendar", COLUMNS)).toEqual({ ...BOARD, layout: "calendar", by: "p-tested" });
  expect(withLayout(BOARD, "calendar", COLUMNS.slice(0, 2))).toEqual({ id: "v-2", name: "By kind", layout: "calendar" });
  expect(withLayout({ ...BOARD, by: "p-tested" }, "list", COLUMNS)).toEqual({ ...BOARD, by: "p-tested", layout: "list" });
});

test("a value as people read it", () => {
  expect(said("true", "check")).toBe("Yes");
  expect(said("maybe", "check")).toBe("maybe");
  expect(said("2026-02-06", "date")).toBe("6 Feb 2026");
  expect(said("2026-02-31", "date")).toBe("2026-02-31");
  expect(said("soon", "date")).toBe("soon");
  expect(said("[[suppliers/hill-farm]]", "page")).toBe("Hill farm");
  expect(said("[[suppliers/hill-farm]]", "page", { "suppliers/hill-farm": "Hill Farm" })).toBe("Hill Farm");
  expect(said("[[constructor]]", "page")).toBe("Constructor");
  expect(said(["a", "b"], "many")).toBe("a, b");
  expect(said({ as_is: "{a: 1}" }, "words")).toBe("{a: 1}");
  expect(said(null, "words")).toBe("");
  expect(said("agents/writer", "who")).toBe("writer");
});

test("how many pages the view has: the server says only how many have the words", () => {
  const group = (name: string | null, count: number) => ({ name, count, rows: [] });
  const by = { ...ALL, by: "p-kind" };
  expect(countOf({ ...rows([]), total: 9, groups: [group(null, 2)] })).toBe(2);
  expect(countOf({ ...rows([], by), total: 9, groups: [group("green", 2), group(null, 1)] })).toBe(3);
  expect(countOf({ ...rows([], by), total: 9, groups: [group("green", 2)], next: "more" })).toBe(9);
  expect(countOf({ ...rows([], { ...by, layout: "calendar" }), total: 9, groups: [group("2026-02-06", 1)] })).toBe(9);
  expect(countOf({ ...rows([], by), total: 2, columns: [column("kind", "many")], groups: [group("green", 2), group("black", 1)] })).toBe(2);
  expect(countOf({ ...rows([]), total: null })).toBeNull();
});

test("leaving a calendar leaves its days too", () => {
  expect(withLayout({ ...ALL, layout: "calendar", by: "p-tested" }, "list", COLUMNS)).toEqual({ ...ALL, layout: "list" });
});

test("a new view has a name that no other has", () => {
  expect(freeName("Board", [])).toBe("Board");
  expect(freeName("Board", ["Board", "Board 2"])).toBe("Board 3");
});

test("a month begins with Monday, and has all its days", () => {
  const month = monthOf("2026-02");
  expect(month).toMatchObject({ name: "February 2026", before: 6, last: "2026-01", next: "2026-03" });
  expect(month.days).toHaveLength(28);
  expect(month.days[5]).toEqual({ day: "2026-02-06", number: 6, week: "Friday" });
  expect(monthOf("2026-12").next).toBe("2027-01");
});

test("a page with nothing below it shows no views, and an emptied one keeps those that somebody saved", () => {
  const rows = (own: object) => ({ all: 0, collection: { format: 1 }, ...own }) as unknown as Rows;
  expect(isBare(rows({}))).toBe(true);
  expect(isBare(rows({ collection: { format: 1, views: [], properties: [] } }))).toBe(true);
  expect(isBare(rows({ all: 1 }))).toBe(false);
  expect(isBare(rows({ collection: { format: 1, views: [{ id: "a", name: "By price", layout: "table" }] } }))).toBe(false);
  expect(isBare(rows({ collection: { format: 1, properties: [{ id: "a" }] } }))).toBe(false);
  // What is wrong is never kept quiet.
  expect(isBare(rows({ problem: "it cannot be read" }))).toBe(false);
  expect(isBare(rows({ unreadable: [{ key: "a/b", problem: "x" }] }))).toBe(false);
});

/// Scenario: web-pages: A text with pages below it
test("pages below a text make no collection of it, and a view or a property does", () => {
  const listed = (own: object) => ({ all: 0, collection: { format: 1 }, ...own }) as unknown as Rows;
  expect(isCollection(listed({ all: 3 }))).toBe(false);
  expect(isCollection(listed({ collection: { format: 1, views: [{ id: "a", name: "By price", layout: "table" }] } }))).toBe(true);
  expect(isCollection(listed({ collection: { format: 1, properties: [{ id: "a" }] } }))).toBe(true);
});

test("one that is empty on every page can still be asked for", () => {
  expect(groupers("list", COLUMNS)).toContain(COLUMNS[3]);
});

test("a tick is said in words", () => {
  const checked = { name: "checked", id: "field:checked", called: "checked", kind: "check" } as const;
  expect(tickWords(checked, "true")).toBe("Checked");
  for (const value of ["false", null, undefined]) expect(tickWords(checked, value)).toBe("Not checked yet");
});

test("the icon and the colour of a tulip are properties like any other", () => {
  const all = ["icon", "color", "price"].map((name) => ({ name, id: `field:${name}`, called: name, kind: "words" as const }));
  expect(groupers("list", all)).toEqual(all);
  expect(all.map(whyQuiet)).toEqual([undefined, undefined, undefined]);
});

test("a type that a single page has is no column, and one press shows it", () => {
  const type = { name: "type", id: "field:type", called: "type", kind: "words" } as Column;
  const other = { name: "Stock", id: "field:Stock", called: "Stock", kind: "number" } as Column;
  const rows = (...all: object[]) => [{ name: null, count: all.length, rows: all.map((fields, at) => ({ key: `fairs/${at}`, fields })) }] as unknown as RowGroup[];
  const seen = (groups: RowGroup[], asked = new Set<string>()) => columnsIn(withRare([type, other], groups), { id: "", name: "", layout: "table" }, asked).map(({ name }) => name);
  expect(seen(rows({ type: "meeting", Stock: 1 }, {}, {}))).toEqual(["Stock"]);
  expect(seen(rows({ type: "meeting" }, { type: "talk" }, {}))).toEqual(["type", "Stock"]);
  expect(seen(rows({ type: "meeting" }, {}), new Set(["field:type"]))).toEqual(["type", "Stock"]);
  // Only this one. A property that somebody chose for one page is there to be filled in.
  expect(seen(rows({ Stock: 1 }, {}))).toEqual(["Stock"]);
});

test("a row whose page is that of a piece of work knows the work", () => {
  const line = (own_page?: string) => ({ key: "sys/tasks/1", title: "Letter", ...(own_page && { own_page }) }) as unknown as TaskLine;
  expect(Object.keys(byOwnPage([line("fairs/letter"), line()]))).toEqual(["fairs/letter"]);
});
