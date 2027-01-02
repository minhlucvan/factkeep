import { expect, test } from "vitest";

import type { Column, Doc, LeadsTo } from "../../client/shapes.ts";
import { linkLines } from "../file-line.ts";
import type { Rows } from "./asked.ts";
import { leadsTo, namesAll, partIn, showsPages, viewsHere, wantsView } from "./shown.ts";

const node = (more: Record<string, unknown> = {}): Doc => ({ type: "part", attrs: { show: "table", to: "/varieties", title: "All varieties", kind: "variety", view: "Board", whole: false, ...more } });
const here = (to: string | null): LeadsTo => ({ to, title: "Varieties", opens: true }) as LeadsTo;

/// Scenario: web-pages: A table between two paragraphs
test("a part is read as the server gives it, and what nobody knows is no part", () => {
  expect(partIn(node())).toEqual({ show: "table", to: "/varieties", title: "All varieties", kind: "variety", view: "Board", whole: false });
  expect(partIn(node({ kind: null, view: null, whole: true }))).toEqual({ show: "table", to: "/varieties", title: "All varieties", kind: null, view: null, whole: true });
  expect(partIn(node({ show: "chart" }))).toBeUndefined();
  expect(partIn({ type: "paragraph" })).toBeUndefined();
});

test("a part leads to its page, to where that page is now, or to nothing", () => {
  const part = (to: string) => partIn(node({ to }))!;
  expect(leadsTo(part("#"), "varieties", {})).toBe("varieties");
  // Somebody moved it, and the text has the old address.
  expect(leadsTo(part("/old"), "a", { "/old": here("varieties") })).toBe("varieties");
  // The server says that nothing is there.
  expect(leadsTo(part("/old"), "a", { "/old": here(null) })).toBeNull();
  // It was put here a moment ago, so no answer has it yet.
  expect(leadsTo(part("/varieties"), "a", {})).toBe("varieties");
  expect(leadsTo(part("https://example.com"), "a", {})).toBeNull();
});

/// Scenario: views: Two pages, two limits
test("a view has what the page sets, and it shows no pages of a place", () => {
  const view = node({ show: "view", to: "/views/low", title: "What is low", kind: null, view: null, set: { below: "600", wrong: 5 } });
  expect(partIn(view)).toEqual({ show: "view", to: "/views/low", title: "What is low", kind: null, view: null, whole: false, set: { below: "600" } });
  expect(partIn(node({ set: null }))).not.toHaveProperty("set");
  expect(showsPages([node({ show: "view", to: "/varieties" })], "varieties", { "/varieties": here("varieties") })).toBe(false);
});

test("the list below the text goes away only if a part shows the same pages", () => {
  const shows = (...parts: Doc[]) => showsPages(parts, "varieties", { "/varieties": here("varieties") });
  expect(shows(node())).toBe(true);
  expect(shows(node({ to: "#", show: "pages" }))).toBe(true);
  expect(shows(node({ show: "tasks" }))).toBe(false);
  expect(shows(node({ to: "/suppliers" }))).toBe(false);
  expect(shows({ type: "paragraph" })).toBe(false);
});

test("a place without views of its own can be looked at in three ways", () => {
  const own = { id: "v1", name: "By plant", layout: "list" } as const;
  expect(viewsHere([own], true)).toEqual([own]);
  const three = viewsHere([], false, { id: "", name: "All", layout: "table" });
  expect(three.map(({ name, layout }) => [name, layout])).toEqual([["Table", "table"], ["Board", "board"], ["Gallery", "gallery"]]);
  const status = { id: "status", name: "status", kind: "choice", empty: false } as unknown as Column;
  expect(viewsHere([], false, { id: "", name: "All", layout: "table" }, [status])[1]?.by).toBe("status");
});

test("a part opens in the view that it names", () => {
  expect(String(wantsView(partIn(node())!))).toBe("view=Board");
  expect(String(wantsView(partIn(node({ view: null }))!))).toBe("");
});

const mention = (text: string): Doc => ({ type: "mention", attrs: { text } });
const line = (...content: Doc[]): Doc => ({ type: "paragraph", content });

test("a link has a line of its own only if nothing else stands in the line", () => {
  const list: Doc = { type: "bulletList", content: [{ type: "listItem", content: [line(mention("[[a/two]]")), { type: "bulletList", content: [{ type: "listItem", content: [line(mention("[[a/three]]"))] }] }] }] };
  const linked: Doc = { type: "text", text: "Four", marks: [{ type: "link", attrs: { href: "/a/four" } }] };
  expect(linkLines([line(mention("[[a/one|one.pdf]]")), list, line(linked), line({ type: "text", text: "[[a/five|five.pdf]]" })])).toEqual(["[[a/one|one.pdf]]", "[[a/two]]", "[[a/three]]", "/a/four", "[[a/five|five.pdf]]"]);
  // In a sentence, or closed in a box, nobody sees it as the page that lies here.
  expect(linkLines([line({ type: "text", text: "See " }, mention("[[a/one]]")), { type: "toggle", content: [line(mention("[[a/one]]"))] }, line(), line({ type: "text", text: "[[a]] and [[b]]" })])).toEqual([]);
});

test("the table does not come by itself if the text has a line for each page that lies here", () => {
  const rows = (keys: string[], more: object = {}) => ({ all: keys.length, groups: [{ name: null, count: keys.length, rows: keys.map((key) => ({ key })) }], ...more }) as unknown as Rows;
  const links = { "[[a/one|one.pdf]]": here("a/one"), "[[Two]]": here("a/two"), "[[Gone]]": here(null) };
  const lines = Object.keys(links);
  const none = () => undefined;
  expect(namesAll(lines, links, rows(["a/one", "a/two"]), none)).toBe(true);
  // One page more, and all of them stand there as before.
  expect(namesAll(lines, links, rows(["a/one", "a/two", "a/three"]), none)).toBe(false);
  // Put in a moment ago, so the server did not say yet where its link leads.
  expect(namesAll([...lines, "[[a/three|3]]"], links, rows(["a/one", "a/two", "a/three"]), (link) => (link === "[[a/three|3]]" ? "a/three" : undefined))).toBe(true);
  // Nobody can say it of pages that did not come.
  expect(namesAll(lines, links, rows(["a/one"], { all: 2 }), none)).toBe(false);
  expect(namesAll(lines, links, rows(["a/one"], { unreadable: [{ key: "a/two", problem: "x" }] }), none)).toBe(false);
  expect(namesAll([], links, rows([]), none)).toBe(false);
});
