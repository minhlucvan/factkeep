import { expect, test } from "vitest";

import type { Trash } from "../../client/shapes.ts";
import { goesToo, linesOf } from "./lines.ts";

const thrown = (key: string, title: string) => ({ id: `F-${key}`, key, version: 2, title, opens: true, file: null, by: { person: "people/ana" }, at: "2026-02-06T09:00:00Z" });
const trash = (total: number, ...pages: Trash["pages"]): Trash => ({ pages, total, complete: pages.length === total, upto: 1 });
const names = (groups: ReturnType<typeof linesOf>) => groups.map(({ name, items }) => [name, ...items.map((item) => item.name)]);

test("each page in the trash can be brought back with a press, as in the design", () => {
  const groups = linesOf(trash(2, thrown("teas/green", "Green tea"), thrown("agents/writer", "Writer")), { before: 0, mayWrite: true });
  expect(names(groups)).toEqual([["Click to bring back", "Green tea", "Writer"]]);
  expect(groups[0]!.items.map(({ id, look, isOff }) => [id, look?.sign, isOff ?? false])).toEqual([
    ["page:teas/green", "doc", false],
    ["page:agents/writer", "agent", false],
  ]);
});

test("a page has the sign and the colour that somebody chose for it", () => {
  const [group] = linesOf(trash(1, { ...thrown("teas/green", "Green tea"), icon: "leaf", color: "green" }), { before: 0, mayWrite: true });
  expect(group!.items[0]!.look).toEqual({ sign: "leaf", tone: "green" });
});

test("pages with one name can be told apart", () => {
  const [group] = linesOf(trash(2, thrown("teas/a", "Tea"), thrown("teas/b", "Tea")), { before: 0, mayWrite: true });
  expect(group!.items.map(({ name }) => name)).toEqual(["Tea (a)", "Tea (b)"]);
});

test("an empty trash says so, and so does an answer that is not here", () => {
  expect(names(linesOf(trash(0), { before: 0, mayWrite: true }))).toEqual([["The trash is empty"]]);
  expect(names(linesOf(undefined, { before: 0, mayWrite: true }))).toEqual([["One moment…"]]);
  expect(names(linesOf(undefined, { before: 0, mayWrite: true, why: "The server is away." }))).toEqual([["The server is away."]]);
});

test("who can only read sees what is there, and cannot bring it back", () => {
  const groups = linesOf(trash(1, thrown("teas/green", "Green tea")), { before: 0, mayWrite: false });
  expect(names(groups)).toEqual([["You can read here, but not bring a page back", "Green tea"]]);
  expect(groups[0]!.items[0]!.isOff).toBe(true);
});

test("all of a long trash can be reached, and the way back too", () => {
  const next = { ...trash(3, thrown("a", "A"), thrown("b", "B")), next: "cursor" };
  expect(names(linesOf(next, { before: 0, mayWrite: true }))).toEqual([["Click to bring back", "A", "B"], [undefined, "1 older"]]);
  const last = trash(3, thrown("c", "C"));
  const groups = linesOf(last, { before: 2, mayWrite: true });
  expect(names(groups)).toEqual([["Click to bring back", "C"], [undefined, "The newest"]]);
  expect(groups[1]!.items.map(({ id, isStay }) => [id, isStay])).toEqual([["newest", true]]);
  // A part whose pages all came back meanwhile still leads to the others.
  expect(names(linesOf(trash(2), { before: 2, mayWrite: true }))).toEqual([["Nothing is left here"], [undefined, "The newest"]]);
});

test("a person reads what goes along with a page, and what does not", () => {
  const from_file = { path: "teas/green.md", folder: "shop" };
  expect(goesToo({ from_file }, true)).toEqual({ says: "Its file teas/green.md goes to the trash of that computer too" });
  expect(goesToo({ from_file: null }, true)).toEqual({});
  expect(goesToo({ from_file: null }, false)).toEqual({ says: "What is in it stays there" });
  expect(goesToo({ from_file }, false)).toEqual({ says: "Its file teas/green.md goes to the trash of that computer too. What is in it stays there" });
});
