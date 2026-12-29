import { expect, test } from "vitest";

import type { Graph, GraphThing, Today } from "../../client/shapes.ts";
import { build } from "../drawing/index.ts";
import { overYes, waitsForMe, withToday } from "../waits.ts";
import { choose, countOf, FIRST } from "./choosing.ts";
import { waitsIn } from "./waiting.ts";
import { belowName, firstWords, heldWords, stateWords, sumWords, viewWords } from "./words.ts";

const thing = (key: string, more: Partial<GraphThing> = {}): GraphThing => ({ key, title: key, kind: "page", place: "varieties", standing: "waits", version: 2, ...more });
const few = (...keys: string[]) => ({ list: keys.map((key) => ({ kind: "page", key, version: 2, title: key, by: "agents/penna", at: "2026-12-29T04:00:00Z" })), total: keys.length, complete: true });
const graph = (...things: GraphThing[]): Graph => ({ things, lines: [], total: things.length, complete: true, upto: 1 });
const day = (more: object): Today => ({ upto: 1, complete: true, ...more }) as unknown as Today;
const KING = graph(thing("varieties/king"), thing("varieties/krim"), thing("orders/spring", { standing: "approved", out_of_date: true }));

/// Scenario: web-graph: The graph and Today say the same
test("what does not wait in Today does not wait in the graph, and both have one number", () => {
  // Ana changed one herself and put the other aside: Today says that nothing waits.
  const calm = day({ yes: few(), own: few("varieties/king"), aside: [{ key: "varieties/krim", version: 2, title: "Krim", until: "2027-01-04" }] });
  const things = build(withToday(KING, calm, true), []).things;
  expect(things.map(({ state }) => state)).toEqual(["apart", "apart", "old"]);
  expect(countOf(things, FIRST, "waits")).toBe(waitsForMe(calm, true));
  expect(choose(things, FIRST, "waits").shown.size).toBe(0);
  expect(stateWords("apart", true)).toBe("Nobody approved this version");
  const busy = day({ yes: few("varieties/king"), own: few("varieties/krim"), questions: { list: [], total: 2, complete: true } });
  const other = build(withToday(KING, busy, true), []).things;
  const total = waitsIn(busy, true);
  expect(countOf(other, FIRST, "waits", total)).toBe(waitsForMe(busy, true));
  // Also if somebody hides what waits.
  expect(countOf(other, { ...FIRST, off: new Set(["varieties"]) }, "waits", total)).toBe(waitsForMe(busy, true));
  expect(sumWords(1, 0, true, 2)).toBe("1 thing, 0 lines. 2 more wait in Today");
  expect(sumWords(0, 0, true, 1)).toBe("Nothing on the map waits. 1 thing waits in Today");
});

test("what Today cannot name for length still waits, and so does all while Today is not known or somebody only reads", () => {
  const long = day({ yes: { ...few("varieties/a"), total: 60 }, own: few("varieties/king") });
  expect(build(withToday(KING, long, true), []).things.map(({ state }) => state)).toEqual(["apart", "waits", "old"]);
  expect(withToday(KING, undefined, true)).toBe(KING);
  expect(withToday(KING, day({}), false)).toBe(KING);
  expect(waitsIn(long, false)).toBe(0);
  expect([viewWords("waits", true), viewWords("waits", false), viewWords("old", true)]).toEqual(["Waits for you", "Waits for a yes", "Out of date"]);
});

/// Scenario: web-graph: What waits and what is out of date
test("an agent whose handbook waits is on the map in this view, though agents are hidden at first", () => {
  const { things } = build(graph(thing("agents/labels", { id: "1", kind: "agent" }), thing("agents/stock", { id: "2", kind: "agent", standing: "approved" })), []);
  expect([...choose(things, FIRST, "waits").shown].map(({ key }) => key)).toEqual(["agents/labels"]);
  expect(choose(things, FIRST, "all").shown.size).toBe(0);
});

/// Scenario: web-graph: What waits and what is out of date
test("what is out of date has a view of its own, also if it waits too", () => {
  const { things } = build(graph(thing("a/1", { out_of_date: true }), thing("a/2", { standing: "approved", out_of_date: true }), thing("a/3", { standing: "approved" })), []);
  expect([...choose(things, FIRST, "old").shown].map(({ key }) => key)).toEqual(["a/1", "a/2"]);
  expect([countOf(things, FIRST, "waits"), countOf(things, FIRST, "old")]).toEqual([1, 2]);
});

/// Scenario: web-graph: Names and no addresses
test("a page is called by its title and a person by their name", () => {
  const links = { "[[suppliers/mill-end-seeds]]": { to: "suppliers/mill-end-seeds", title: "Mill End Seeds", opens: false, heading: null }, "[[gone]]": { to: null, many: 0 } };
  expect(heldWords("[[suppliers/mill-end-seeds]]", links)).toBe("Mill End Seeds");
  expect(heldWords(["people/ruta", "agents/penna", "40"], links)).toBe("Ruta, penna, 40");
  expect(heldWords("[[gone]]", links)).toBe("gone");
  expect(heldWords("ask people/ruta", links)).toBe("ask people/ruta");
  expect(heldWords("2027-01-18", links)).toBe("18 Jan 2027");
  const doc = { type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "From [[suppliers/mill-end-seeds]] or [[gone|another one]]." }] }] };
  expect(firstWords(doc, links)).toBe("From Mill End Seeds or another one.");
  const { things } = build(graph(thing("people/ana", { title: "ana", kind: "person", standing: undefined }), thing("people/ben", { id: "1", title: "Ben of the shop", kind: "person" }), thing("agents/penna", { title: "penna", kind: "agent", standing: undefined })), []);
  expect(things.map(({ title }) => title)).toEqual(["Ana", "Ben of the shop", "penna"]);
  // A value has no title of its own. Today may know what it is about.
  const prices = graph(thing("prices/blue-lake", { kind: "value", title: "blue-lake", standing: "nobody" }), thing("prices/chioggia", { kind: "value", title: "chioggia" }));
  const waits = day({ stopped: { ...few("prices/chioggia"), list: [{ key: "prices/chioggia", title: "What a kilo of Chioggia costs us" }] } });
  expect(build(withToday(prices, waits, true), []).things.map(({ title }) => title)).toEqual(["Blue lake", "What a kilo of Chioggia costs us"]);
});

/// Scenario: web-frame: A value changed after a yes
/// Scenario: web-graph: A value that nobody is asked about
test("a value that somebody changed after a yes waits in neither, and both show it with what was approved", () => {
  const value = (key: string, more: Partial<GraphThing> = {}) => thing(key, { kind: "value", title: key.split("/")[1]!, value: "88", waits_value: "61", ...more });
  const garden = graph(value("seeds/germination"), value("seeds/stopped"), value("seeds/later"), value("seeds/new", { standing: "nobody", value: "3", waits_value: undefined }), thing("beds/plan"));
  const now = day({ yes: few(), stopped: few("seeds/stopped"), aside: [{ key: "seeds/later", version: 2, title: "later", until: "2027-01-04" }] });
  expect(overYes(garden, now, true)).toEqual([{ key: "seeds/germination", was: "88", now: "61" }]);
  expect(overYes(garden, now, false)).toEqual([]);
  expect(overYes(garden, undefined, true)).toEqual([]);
  const { things } = build(withToday(garden, now, true), []);
  const [germination] = things;
  expect(countOf(things, FIRST, "waits", waitsIn(now, true))).toBe(1);
  expect(belowName(germination!, true)).toBe("88, 61 is not approved");
  // It is found among what is not approved, and not only by its colour.
  expect([...choose(things, FIRST, "none").shown].map(({ key }) => key)).toEqual(["seeds/germination", "seeds/later", "seeds/new", "beds/plan"]);
  expect(viewWords("none", true)).toBe("Not approved yet");
});
