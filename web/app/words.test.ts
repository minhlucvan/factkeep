import { expect, test } from "vitest";

import { Refusal } from "../client/wire.ts";
import { lookOf } from "./looks.ts";
import { ago, daysAgo, isMandate, mandateAddress, mandateAt, mandateName, namesIn, nameInWords, nameOf, parents, placeName, runWith, sentence, whyOf } from "./words.ts";

test("names for programs become names for people, and two never look the same", () => {
  expect(["agents/stock-watcher", "people/anna-lee", "people/a/b", "people/you", "people/x--y"].map(nameOf)).toEqual(["stock-watcher", "Anna Lee", "A / B", "people/you", "X--y"]);
  expect([placeName("trials/2026-02-06"), placeName("a/how-we-work"), placeName("a/b", "teas and more"), placeName("a/b", "iOS app")]).toEqual(["2026-02-06", "How we work", "Teas and more", "iOS app"]);
  const all = [
    { key: "a/one", page: { title: "Prices" }, written: null },
    { key: "a/two", page: { title: "prices " }, written: null },
    { key: "a/three", page: null, written: null },
  ];
  expect(all.map(({ key }) => namesIn(all)(key))).toEqual(["Prices (one)", "prices  (two)", "Three"]);
  expect([parents("a/b/c"), parents("a"), sentence("you only see"), sentence("Why?")]).toEqual([["a", "a/b"], [], "You only see.", "Why?"]);
});

test("a property is called in words, and a day or a number in its name stays one", () => {
  expect(["stock_g", "stock-left", "week_48", "due_2026-02-06", "size_10_12", "a--b", "_own"].map(nameInWords)).toEqual(["Stock g", "Stock left", "Week 48", "Due 2026-02-06", "Size 10_12", "A--b", "_own"]);
});

test("a time is said as people say it, and what lies ahead is said whole", () => {
  const now = new Date(2026, 1, 6, 12, 0).getTime();
  const at = (...when: [number, number, number, number]) => ago(new Date(2026, when[0], when[1], when[2], when[3]).getTime(), now);
  expect([at(1, 6, 11, 59), at(1, 6, 11, 40), at(1, 6, 9, 0), at(1, 5, 9, 30), at(0, 2, 9, 0)]).toEqual(["1 min ago", "20 min ago", "3 h ago", "yesterday, 09:30", "2 Jan"]);
  expect(ago(new Date(2025, 0, 2).getTime(), now)).toBe("2 Jan 2025");
  expect(at(1, 6, 13, 0)).toContain("13:00");
});

test("Today counts the days", () => {
  const now = Date.parse("2026-02-06T12:00:00Z");
  const [hour, day] = [3_600_000, 86_400_000];
  expect([2 * hour, 23 * hour, day, 2 * day, 59 * day, 60 * day, 90 * day].map((passed) => daysAgo(now - passed, now))).toEqual(["2 h ago", "23 h ago", "yesterday", "2 days ago", "59 days ago", "2 months ago", "3 months ago"]);
  expect(daysAgo(now + hour, now)).toBe(ago(now + hour, now));
});

test("a page keeps its look, and only a sign is a sign", () => {
  const look = lookOf("teas/zhu", { icon: "leaf" });
  expect(look).toEqual({ sign: "leaf", tone: lookOf("teas/zhu", {}).tone });
  expect(lookOf("teas/zhu", { icon: "🍅" }).own).toBe("🍅");
  expect(lookOf("teas/zhu", { icon: "leaf", color: "red" })).toEqual({ sign: "leaf", tone: "red" });
  expect(lookOf("handbook", { icon: "🍅", color: "pink" })).toEqual({ sign: "book", tone: "pink", own: "🍅" });
  for (const none of ["purple", "Red", "constructor", ""]) expect(lookOf("teas/zhu", { icon: "leaf", color: none })).toEqual(look);
  for (const none of ["A", "<img src=x>", "constructor", ""]) expect(lookOf("teas/zhu", { icon: none })).toEqual(lookOf("teas/zhu", {}));
  expect([lookOf("teas", null).sign, lookOf("teas/a", { table: true }).sign, lookOf("teas/a", { icon: "day" }).sign]).toEqual(["folder", "sheet", "sun"]);
  expect([lookOf("handbook", null), lookOf("agents/writer", {}).sign, lookOf("constructor", {}).sign]).toEqual([{ sign: "book", tone: "blue" }, "agent", "doc"]);
});

test("a mandate has an address of its own, also with the pages that it is about", () => {
  for (const [key, address] of [
    ["mandates/tea-prices", "/trust/tea-prices"],
    ["mandates/prices/tea", "/trust/prices/tea"],
    ["shop/mandates/tea-prices", "/trust/shop/mandates/tea-prices"],
  ] as const) {
    expect(mandateAddress(key)).toBe(address);
    expect(mandateAt(address.slice("/trust/".length))).toBe(key);
  }
  expect([mandateName("shop/mandates/tea-prices"), mandateName("mandates/tea", "Prices from Harbour Roast")]).toEqual(["Tea prices", "Prices from Harbour Roast"]);
  expect(["mandates", "sys/mandates/tea", "shop/tea", "mandates-old/a"].filter(isMandate)).toEqual([]);
});

test("a task or a draft says to which work it belongs", () => {
  expect(["sys/tasks/2026-a/step-1", "sys/drafts/2026-a/step-12/3", "sys/drafts/2026-a/step-2-photo/1"].map(runWith)).toEqual(["sys/runs/2026-a", "sys/runs/2026-a", "sys/runs/2026-a"]);
  expect(["sys/tasks/buy", "sys/drafts/buy/1", "shop/step-1", "sys/drafts/a/steps/1"].map(runWith)).toEqual([undefined, undefined, undefined, undefined]);
});

/// Scenario: web-frame: The server does not know a part yet
test("nobody reads that a route is missing", () => {
  const none = new Refusal(404, { code: "not_found", message: "there is no such route: see docs/server.md" });
  const older = new Refusal(404, { code: "unknown_name", message: "there is no action `place.move`, and nothing here has a name like it" });
  expect([older.isUnknown, whyOf(older)]).toEqual([true, "This server cannot do that yet."]);
  expect([none.isUnknown, new Refusal(404, { code: "not_found", message: "there is no page `a`" }).isUnknown]).toEqual([true, false]);
  expect(whyOf(none)).toBe("This server cannot do that yet.");
  expect(whyOf(new Refusal(403, { code: "forbidden", message: "ask Ana" }))).toBe("Ask Ana.");
});

test("a page without a title is Untitled wherever its name stands", () => {
  expect(namesIn([{ key: "trials/x", page: { title: " " }, written: null }])("trials/x")).toBe("Untitled");
});
