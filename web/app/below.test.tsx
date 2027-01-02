import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Below as One, Page, Reviewed } from "../client/shapes.ts";
import { GoingContext, type Going } from "./using.tsx";
import { Below, comparisonsOf, isAllThere, staysAsItIs, toRead, whatMoved } from "./below.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const by = { person: "people/ben" };
const price: One = { key: "prices/milk", used: 1, version: 2, was: 1.2, now: 1.5, by, at: null };
const guide: One = { key: "notes/guide", used: 3, version: 5, title: "Guide", by, at: null };
const page = (below: One[], more: object = {}) => ({ key: "notes/shop", version: 2, newest: 2, trashed: false, below, moved: below.map(({ key, version }) => ({ key, version })), values: [], ...more }) as unknown as Page;
const told = (since: number | null, more: object = {}) => ({ version: 5, since, blocks: [{ n: 0, marks: [], shape: "paragraph", change: "gone", text: "Open on Monday" }, { n: 0, marks: [], shape: "paragraph", change: "new", text: "Open on Friday" }], ...more }) as unknown as Reviewed;
const drawn = (all: readonly One[], answers: Readonly<Record<string, Reviewed>> = {}) =>
  renderToStaticMarkup(<GoingContext value={going}><Below all={all} told={answers} /></GoingContext>).replaceAll(/<[^>]+>/g, " ").replaceAll(/ +/g, " ");
const question = comparisonsOf([guide])[0]!;

/// Scenario: decide-today: A corrected page that is out of date gets its yes
test("whoever says yes to a page that is out of date sees what changed below it, old and new", () => {
  expect(drawn([price])).toMatch(/Milk .*was: 1\.2 .*now: 1\.5/);
  expect(question).toBe("/api/artifact?key=notes%2Fguide&version=5&since=3");
  const both = drawn([guide], { [question]: told(3) });
  expect(both).toContain("Guide");
  expect(both).toContain("Open on Monday");
  expect(both).toContain("Open on Friday");
});

/// Scenario: decide-today: What moved is not on the screen yet
test("nobody can say yes before all of it is there", () => {
  expect(isAllThere([price], {})).toBe(true);
  expect(isAllThere([guide], {})).toBe(false);
  expect(drawn([guide])).toContain("The comparison is not here yet.");
  expect(isAllThere([guide], { [question]: told(3) })).toBe(true);
  // An answer that compares nothing, or something else, or that nobody can read.
  for (const wrong of [told(null), told(4), told(3, { version: 6 }), told(3, { unreadable: "no" })]) expect(isAllThere([guide], { [question]: wrong })).toBe(false);
  // The value of then cannot be read, or what is there now is gone.
  expect(isAllThere([{ ...price, was: undefined }], {})).toBe(false);
  expect(isAllThere([{ ...price, version: null }], {})).toBe(false);
});

test("a value that stands in the line of the page already is not told twice, and a page always is", () => {
  const values = [{ cite: 0, key: "prices/milk", title: null, name: null, was: "1.20", now: "1.50", by, at: null }, { cite: 1, key: "notes/guide", title: "Guide", name: "open", was: "Monday", now: "Friday", by, at: null }];
  expect(toRead(page([price, guide], { values })).map(({ key }) => key)).toEqual(["notes/guide"]);
  expect(toRead(page([price, guide])).length).toBe(2);
});

test("a yes can say that a page is still right only where the server takes it", () => {
  expect(staysAsItIs(page([price]))).toBe(true);
  // What moved further down has to be mended there first.
  expect(staysAsItIs(page([]))).toBe(false);
  expect(staysAsItIs(page([price], { key: "sys/drafts/may/1" }))).toBe(false);
  expect(staysAsItIs(page([{ ...price, version: null }]))).toBe(false);
  expect(staysAsItIs(page([price], { values: [{ key: "prices/milk", was: "1.20", now: null }] }))).toBe(false);
});

/// Scenario: web-pages: A page is out of date
test("one line tells what changed below a page, and says if there is more to read than it can hold", () => {
  const changed = (more: object = {}) => ({ [question]: told(3, { blocks: [], properties: [{ name: "stock", called: "Grams left", type: "number", was: "310", now: "140" }], ...more }) });
  const of = (below: One[], answers = {}, more: object = {}) => whatMoved(page(below, more), answers, { "prices/milk": "Milk" });
  expect(of([guide], changed())).toEqual({ pages: [{ key: "notes/guide", title: "Guide", changes: [{ name: "Grams left", was: "310", now: "140" }], hasMore: false, isGone: false }], isAll: true });
  // Its text changed too, or nobody knows yet what did: that has to be opened first.
  expect(of([guide], changed({ blocks: [{ n: 0, marks: [], shape: "paragraph", change: "new", text: "Tea" }] }))).toMatchObject({ pages: [{ changes: [{ name: "Grams left" }], hasMore: true }], isAll: false });
  expect(of([guide])).toMatchObject({ pages: [{ title: "Guide", changes: [], hasMore: true }], isAll: false });
  expect(of([price])).toMatchObject({ pages: [{ title: "Milk", changes: [{ was: "1.2", now: "1.5" }], hasMore: false }], isAll: true });
  // What the text of the page says of it comes with the name of the value.
  const value = { cite: 0, key: "prices/milk", title: "Milk", name: "price_per_kg", was: "1.20", now: "1.50", by, at: null };
  expect(of([price], {}, { values: [value, { ...value, cite: 1 }] })).toMatchObject({ pages: [{ title: "Milk", changes: [{ name: "Price per kg", was: "1.20", now: "1.50" }] }], isAll: true });
  // More than a line can hold is none of its business.
  const many = [1, 2, 3, 4].map((n) => ({ name: `p${n}`, called: `P${n}`, was: "1", now: "2" }));
  expect(of([guide], changed({ properties: many }))).toMatchObject({ pages: [{ changes: [{ name: "P1" }, { name: "P2" }, { name: "P3" }], hasMore: true }], isAll: false });
  expect(of([], {}, { moved: [{ key: "notes/guide", version: 5 }] })).toMatchObject({ pages: [{ title: "Guide", hasMore: true }] });
});
