import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Graph, GraphLine, GraphThing } from "../../client/shapes.ts";
import { Drawing } from "./drawing.tsx";
import { settle } from "./layout.ts";
import { allOf, build, carriesOld, changedBelow, followsFrom, needsLook, restsOnOlder, type Thing } from "./things.ts";
import { trace } from "./trace.ts";

const page = (key: string, more: Partial<GraphThing> = {}): GraphThing => ({ key, title: key.split("/").at(-1)!, kind: "page", place: key.split("/")[0]!, standing: "nobody", version: 1, ...more });
const line = (from: number, to: number, kind: GraphLine["kind"] = "rests"): GraphLine => ({ from: from, to, kind });
const graph = (things: GraphThing[], lines: GraphLine[] = []): Graph => ({ things, lines, total: things.length, complete: true, upto: 1 });
const names = (all: Iterable<Thing>) => [...all].map(({ key }) => key);
const KINDS = { rests: true, links: true, made: false, approved: false };

test("things and their lines are enough for a drawing, and without a choice all of it is drawn", () => {
  const { things } = build(graph([page("a/1"), page("a/2"), page("a/3")], [line(1, 0), line(2, 0, "made")]), []);
  const { shown, lines } = allOf(things);
  expect([shown.size, lines.length]).toEqual([3, 2]);
  const small = renderToStaticMarkup(<Drawing things={things} name="What is around it" onChoose={() => undefined} />);
  expect(small).toContain('aria-label="What is around it"');
  expect(small.match(/<canvas/g)).toHaveLength(1);
});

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

test("all that follows is found once, also in a circle", () => {
  const { things } = build(graph([page("a/1"), page("a/2"), page("a/3")], [line(1, 0), line(2, 1), line(0, 2)]), []);
  expect(names(followsFrom(things[0]!))).toEqual(["a/2", "a/3"]);
});

/// Scenario: web-graph: Things that rest on each other in a circle
test("each thing stands in a trace once", () => {
  const { things } = build(graph([page("a/1"), page("a/2"), page("a/3")], [line(1, 0), line(2, 1), line(0, 2)]), []);
  const { shown } = allOf(things);
  const { cards } = trace(things[0]!, shown, KINDS, new Set());
  expect(names(cards.keys()).sort()).toEqual(["a/1", "a/2", "a/3"]);
});

/// Scenario: web-graph: More than fit in a column
test("a long column shows eight, first those that need a look, and the rest after a press", () => {
  const { things } = build(graph([page("a/base"), ...Array.from({ length: 12 }, (_, at) => page(`b/${at}`, { out_of_date: at === 11 }))], Array.from({ length: 12 }, (_, at) => line(at + 1, 0))), []);
  const { shown } = allOf(things);
  const short = trace(things[0]!, shown, KINDS, new Set());
  expect([short.cards.size, short.more.map(({ count }) => count)]).toEqual([9, [4]]);
  expect(names(short.cards.keys())[1]).toBe("b/11");
  expect(trace(things[0]!, shown, KINDS, new Set([short.more[0]!.id])).cards.size).toBe(13);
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
