import { expect, test } from "vitest";

import type { Graph, GraphLine, GraphThing } from "../../client/shapes.ts";
import { build, type Thing } from "../drawing/index.ts";
import { beginning, choose, countOf, FIRST, type Filters } from "./choosing.ts";
import { mayRefuse, mayTake } from "./taking.ts";

const page = (key: string, more: Partial<GraphThing> = {}): GraphThing => ({ key, title: key.split("/").at(-1)!, kind: "page", place: key.split("/")[0]!, standing: "nobody", version: 1, ...more });
const line = (from: number, to: number, kind: GraphLine["kind"] = "rests"): GraphLine => ({ from: from, to, kind });
const graph = (things: GraphThing[], lines: GraphLine[] = []): Graph => ({ things, lines, total: things.length, complete: true, upto: 1 });
const names = (all: Iterable<Thing>) => [...all].map(({ key }) => key);

/** A price, a page that rests on it, one that rests on that page, one that only links, and one alone. */
const SHOP = graph(
  [page("prices/milk", { kind: "value", standing: "waits", value: "2", waits_value: "3", version: 2 }), page("menu/latte"), page("menu/offer", { standing: "approved", out_of_date: true }), page("notes/idea"), page("notes/alone"), page("sys/tasks/2026-12-28-a/one", { kind: "task", place: "tasks", standing: undefined })],
  [line(1, 0), line(2, 1), line(3, 1, "links"), line(5, 4, "made")],
);
const shop = () => build(SHOP, []).things;
const look = (filters: Partial<Filters> = {}, view: Parameters<typeof choose>[2] = "all", chosen?: Thing, things = shop()) => choose(things, { ...FIRST, ...filters }, view, chosen);

/// Scenario: web-graph: Opening the graph
test("at first there are pages and values, with what they rest on and link to", () => {
  const { shown, lines } = look();
  expect(names(shown)).toEqual(["prices/milk", "menu/latte", "menu/offer", "notes/idea", "notes/alone"]);
  expect(lines.map(({ kind }) => kind)).toEqual(["rests", "rests", "links"]);
});

/// Scenario: web-graph: What waits and what is out of date
test("what waits comes with all that rests on it, and is counted alone", () => {
  expect(names(look({}, "waits").shown)).toEqual(["prices/milk", "menu/latte", "menu/offer"]);
  expect(countOf(shop(), FIRST, "waits")).toBe(1);
  expect(names(look({}, "old").shown)).toEqual(["menu/offer"]);
  expect(countOf(shop(), FIRST, "old")).toBe(1);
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
  expect(mayRefuse(milk!, { ...review, moved: ["a/b"] }, "approve")).toBe(true);
  for (const more of [{ latest: 3 }, { version: 3 }, { gone: true }]) expect(mayRefuse(milk!, { ...review, ...more }, "approve")).toBe(false);
  expect(mayRefuse(milk!, review, "work")).toBe(false);
  for (const more of [{ moved: ["a/b"] }, { unchecked: true }, { gone: true }, { unreadable: "broken" }]) expect(mayTake(milk!, { ...review, ...more }, "approve")).toBe(false);
});

test("a trace begins at what waits, or else at the page or value with the most lines, and at a person only if nothing else is there", () => {
  expect(beginning(shop())?.key).toBe("prices/milk");
  const ana = page("people/ana", { kind: "person", standing: undefined });
  const task = page("sys/tasks/2026-12-28-a/one", { kind: "task", place: "tasks", standing: undefined });
  const quiet = [ana, page("teas/alone"), page("teas/zhu"), page("teas/mao"), page("prices/zhu", { kind: "value", value: "4" }), page("teas/offer")];
  // Ana made all of it, and that is no line of what belongs together.
  const made = [1, 2, 3, 4, 5].map((from) => line(from, 0, "made"));
  const of = (things: GraphThing[], lines: GraphLine[] = []) => beginning(build(graph(things, lines), []).things)?.key;
  expect(of(quiet, [...made, line(5, 3), line(3, 4), line(2, 3, "links")])).toBe("teas/mao");
  // What it rests on counts as much as what leads to it.
  expect(of(quiet, [...made, line(5, 4), line(5, 3, "links")])).toBe("teas/offer");
  expect(of(quiet, made)).toBe("teas/alone");
  expect(of([ana, task], [line(1, 0, "made")])).toBe(task.key);
  expect(of([ana])).toBe("people/ana");
  expect(of([])).toBeUndefined();
});
