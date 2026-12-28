import { expect, test } from "vitest";

import type { Graph, GraphLine, GraphThing } from "../../client/shapes.ts";
import { build, carriesOld, changedBelow, followsFrom, needsLook, restsOnOlder, type Thing } from "./things.ts";
import { choose, countOf, FIRST, type Filters } from "./choosing.ts";
import { settle } from "./layout.ts";
import { trace } from "./trace.ts";
import { mayTake } from "./taking.ts";

const page = (key: string, more: Partial<GraphThing> = {}): GraphThing => ({ key, title: key.split("/").at(-1)!, kind: "page", place: key.split("/")[0]!, standing: "nobody", version: 1, ...more });
const line = (from: number, to: number, kind: GraphLine["kind"] = "rests"): GraphLine => ({ from: from, to, kind });
const graph = (things: GraphThing[], lines: GraphLine[] = []): Graph => ({ things, lines, total: things.length, complete: true });
const names = (all: Iterable<Thing>) => [...all].map(({ key }) => key);

/** A price, a page that rests on it, one that rests on that page, one that only links, and one alone. */
const SHOP = graph(
  [page("prices/milk", { kind: "value", standing: "waits", value: "2", waits_value: "3", version: 2 }), page("menu/latte"), page("menu/offer", { standing: "approved", out_of_date: true }), page("notes/idea"), page("notes/alone"), page("sys/tasks/2026-12-28-a/one", { kind: "task", place: "tasks", standing: undefined })],
  [line(1, 0), line(2, 1), line(3, 1, "links"), line(5, 4, "made")],
);
const shop = () => build(SHOP, []).things;
const look = (filters: Partial<Filters> = {}, view: Parameters<typeof choose>[2] = "all", chosen?: Thing, things = shop()) => choose(things, { ...FIRST, ...filters }, view, chosen);

test("the largest six places have a colour, and all others are other places", () => {
  const many = ["a", "b", "c", "d", "e", "f", "g"].flatMap((place, at) => Array.from({ length: 9 - at }, (_, one) => page(`${place}/${one}`)));
  const { things, places } = build(graph([...many, page("readme")]), [{ key: "b", name: "Beans" }]);
  expect(places.map(({ key }) => key)).toEqual(["b", "a", "c", "d", "e", "f"]);
  expect(places[0]!.name).toBe("Beans");
  expect(new Set(places.map(({ dot }) => dot)).size).toBe(6);
  expect(things.find(({ key }) => key === "g/0")!.place).toBeUndefined();
  expect(things.find(({ key }) => key === "readme")!.place).toBeUndefined();
});

test("a line that leads to nothing in the answer is left out", () => {
  const { things } = build(graph([page("a/1"), page("a/2")], [line(0, 7), line(0, 1)]), []);
  expect(things[0]!.out).toHaveLength(1);
});

/// Scenario: web-graph: Opening the graph
test("at first there are pages and values, with what they rest on and link to", () => {
  const { shown, lines } = look();
  expect(names(shown)).toEqual(["prices/milk", "menu/latte", "menu/offer", "notes/idea", "notes/alone"]);
  expect(lines.map(({ kind }) => kind)).toEqual(["rests", "rests", "links"]);
});

/// Scenario: web-graph: What waits and what is out of date
test("what needs a look comes with all that rests on it, and is counted alone", () => {
  expect(names(look({}, "waits").shown)).toEqual(["prices/milk", "menu/offer", "menu/latte"]);
  expect(countOf(shop(), FIRST, "waits")).toBe(2);
});

test("how something looks says first what a person has to do", () => {
  const { things } = build(graph([page("a/1", { standing: "waits", out_of_date: true }), page("a/2", { standing: "approved", out_of_date: true }), page("a/3", { standing: "refused" }), page("ana", { kind: "person", standing: undefined })]), []);
  expect(things.map(({ state }) => state)).toEqual(["waits", "old", "refused", "none"]);
  expect(things.filter(needsLook).map(({ key }) => key)).toEqual(["a/1", "a/2"]);
});

/// Scenario: web-graph: The way of a new version is red
test("a line is red if it holds an older version, or leads on from something out of date", () => {
  const old = { standing: "approved", out_of_date: true } as const;
  const { things } = build(
    graph([page("a/value", { kind: "value", standing: "waits" }), page("a/plan", old), page("a/order", old), page("a/new"), page("a/links", old)], [{ ...line(1, 0), behind: true }, line(2, 1), line(3, 0), line(4, 1, "links")]),
    [],
  );
  const [value, plan, order] = things;
  expect(things.flatMap(({ out }) => out).map(carriesOld)).toEqual([true, true, false, false]);
  // What was written on the newest version is not among them.
  expect(names(restsOnOlder(value!))).toEqual(["a/plan", "a/order"]);
  expect([plan!, order!].map((one) => names(changedBelow(one)))).toEqual([["a/value"], ["a/value"]]);
});

/// Scenario: web-graph: Nothing leads there
test("what has no line of a kind that is shown is not connected", () => {
  expect(names(look({}, "alone").shown)).toEqual(["notes/alone"]);
  expect(names(look({ lines: { ...FIRST.lines, links: false } }, "alone").shown)).toEqual(["notes/idea", "notes/alone"]);
});

/// Scenario: web-graph: A kind of thing is hidden
test("whoever chooses a hidden thing sees it", () => {
  const things = shop();
  const [milk, , , , , task] = things;
  expect(names(look({ off: new Set(["prices"]) }, "all", undefined, things).shown)).not.toContain("prices/milk");
  expect(look({}, "all", task, things).shown.has(task!)).toBe(true);
  expect(look({ off: new Set(["prices"]) }, "all", milk, things).shown.has(milk!)).toBe(true);
  expect(look({ kinds: { ...FIRST.kinds, value: false } }, "all", milk, things).shown.has(milk!)).toBe(true);
  // It is not in this view, so all of them are shown.
  expect(look({}, "alone", milk, things).shown.size).toBe(5);
});

test("all that follows is found once, also in a circle", () => {
  const { things } = build(graph([page("a/1"), page("a/2"), page("a/3")], [line(1, 0), line(2, 1), line(0, 2)]), []);
  expect(names(followsFrom(things[0]!))).toEqual(["a/2", "a/3"]);
});

/// Scenario: web-graph: Things that rest on each other in a circle
test("each thing stands in a trace once", () => {
  const { things } = build(graph([page("a/1"), page("a/2"), page("a/3")], [line(1, 0), line(2, 1), line(0, 2)]), []);
  const { shown } = look({}, "all", undefined, things);
  const { cards } = trace(things[0]!, shown, FIRST.lines, new Set());
  expect(names(cards.keys()).sort()).toEqual(["a/1", "a/2", "a/3"]);
});

/// Scenario: web-graph: More than fit in a column
test("a long column shows eight, first those that need a look, and the rest after a press", () => {
  const { things } = build(graph([page("a/base"), ...Array.from({ length: 12 }, (_, at) => page(`b/${at}`, { out_of_date: at === 11 }))], Array.from({ length: 12 }, (_, at) => line(at + 1, 0))), []);
  const { shown } = look({}, "all", undefined, things);
  const short = trace(things[0]!, shown, FIRST.lines, new Set());
  expect([short.cards.size, short.more.map(({ count }) => count)]).toEqual([9, [4]]);
  expect(names(short.cards.keys())[1]).toBe("b/11");
  expect(trace(things[0]!, shown, FIRST.lines, new Set([short.more[0]!.id])).cards.size).toBe(13);
});

test("the map is the same each time, nothing lies on something else, and what was there stays there", () => {
  const all = graph(Array.from({ length: 60 }, (_, at) => page(`a/${at}`)), Array.from({ length: 40 }, (_, at) => line(at + 1, 0)));
  const [one, two] = [build(all, []).things, build(all, []).things];
  for (const things of [one, two]) for (const _ of settle(things)) continue;
  expect(one.map(({ x, y }) => [x, y])).toEqual(two.map(({ x, y }) => [x, y]));
  for (const [at, thing] of one.entries()) for (const other of one.slice(at + 1)) expect(Math.hypot(thing.x - other.x, thing.y - other.y)).toBeGreaterThan(thing.r + other.r);
  const again = build(all, [], one).things;
  for (const _ of settle(again)) continue;
  expect(again.map(({ x, y }) => [x, y])).toEqual(one.map(({ x, y }) => [x, y]));
});

const review = { version: 2, latest: 2, shown: "mark", unchecked: false, gone: false, moved: [] as string[], standing: "waiting" as const };
/// Scenario: web-graph: A newer version came meanwhile
test("a yes is only for the version that stands in the graph", () => {
  const [milk, latte] = shop();
  expect(mayTake(milk!, review, "approve")).toBe(true);
  expect(mayTake(milk!, { ...review, version: 3 }, "approve")).toBe(false);
  expect(mayTake(milk!, { ...review, latest: 3 }, "approve")).toBe(false);
  expect(mayTake(milk!, undefined, "approve")).toBe(false);
  expect(mayTake(milk!, review, "work")).toBe(false);
  // A page is read before anybody says yes to it.
  expect(mayTake({ ...latte!, standing: "waits", version: 2 }, review, "approve")).toBe(false);
});

/// Scenario: web-graph: Something below the value moved
test("what rests on something newer, or cannot be checked, gets no yes", () => {
  const [milk] = shop();
  for (const more of [{ moved: ["a/b"] }, { unchecked: true }, { gone: true }, { unreadable: "broken" }]) expect(mayTake(milk!, { ...review, ...more }, "approve")).toBe(false);
});
