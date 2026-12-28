import { expect, test } from "vitest";

import type { MandateLine } from "../../client/shapes.ts";
import { checkName, dayTyped, daysToPick, didSoFar, exampleDay, givenBy, howItWent, inWords, pausedBy, resultOf, undoAsk, untilWords, whatMoved } from "./telling.ts";

const at = (day: number, hour = 10) => new Date(2026, 5, day, hour).getTime();
const NOW = at(20);
const line = (own: Partial<MandateLine>): MandateLine => ({ mandate: "sys/mandates/tea-prices", approved: 1, over: false, today: 0, accepted: 0, stopped: 0, corrected: 0, of_last: 0, says: { until: "2026-06-30", covers: {} }, ...own });

test("a list tells what one did and until when", () => {
  expect(didSoFar(line({ accepted: 1064, stopped: 6 }))).toBe("1,064 accepted, 6 left to you");
  expect(didSoFar(line({}))).toBe("0 accepted, none left to you");
  expect(untilWords(line({ over: true }))).toBe("It is over");
  expect(untilWords(line({}))).toMatch(/^until .*30/);
});

test("few corrections stand beside how many were looked at", () => {
  const went = { ...line({ accepted: 64, today: 2, stopped: 6, corrected: 1, of_last: 50 }), sample: 11, looked: 0 };
  expect(howItWent(went)).toBe("64 accepted, 2 of them today. 6 left to you. 1 of the last 50 corrected; with 3 it pauses. 11 picked for you to check, none checked.");
  expect(howItWent({ ...line({}), sample: 0, looked: 0 })).toBe("0 accepted. None left to you.");
});

test("who paused it is a person or the mandate itself", () => {
  const paused = { at: new Date(at(20, 8)).toISOString(), why: "" };
  expect(pausedBy({ ...paused, by: "people/ana" }, "people/ana", NOW)).toBe("by you, today");
  expect(pausedBy({ ...paused, by: "people/ben", at: new Date(at(19)).toISOString() }, "people/ana", NOW)).toMatch(/^by Ben, yesterday$/);
  expect(pausedBy({ ...paused, by: null }, "people/ana", NOW)).toBe("by itself, after corrections, today");
});

test("a sentence keeps its places in plain words", () => {
  expect(inWords([{ text: "Changes in " }, { place: "shop/market" }, { text: "." }], { "shop/market": "The market" })).toBe("Changes in The market.");
  expect(checkName("moves-at-most")).toBe("Moves little");
  expect(checkName("one-of-tomorrow")).toBe("one-of-tomorrow");
  expect(whatMoved({ moved: { was: 40, now: 9 } })).toEqual(["40 to 9"]);
  expect(whatMoved({ moved: { now: { price: 4 } } })).toEqual(['{"price":4}']);
  expect(whatMoved({})).toEqual([]);
});

test("one can pick the first day, and none before it", () => {
  const names = (given?: number) => daysToPick(given === undefined ? undefined : new Date(given).toISOString(), NOW).map(({ name }) => name);
  expect(names(at(1))).toEqual(["today", "yesterday", "13 June", "1 June, its first day"]);
  expect(names(at(19))).toEqual(["today", "yesterday, its first day"]);
  expect(names(at(20, 1))).toEqual(["today"]);
  // A day begins at midnight of whoever looks.
  expect(daysToPick(undefined, NOW)[0]?.at).toBe(new Date(2026, 5, 20).toISOString());
  expect(dayTyped("2026-06-02", NOW)?.at).toBe(new Date(2026, 5, 2).toISOString());
  expect(exampleDay(NOW)).toBe("2026-06-13");
  expect(dayTyped(exampleDay(NOW), NOW)?.id).toBe("2026-06-13");
  for (const wrong of ["", "June", "2026-02-31", "2026-06-21"]) expect(dayTyped(wrong, NOW)).toBeUndefined();
});

test("the second press takes back what stood on the screen", () => {
  const from = daysToPick(undefined, NOW)[0]!;
  expect(undoAsk("sys/mandates/x", from)).toEqual({ mandate: "sys/mandates/x", since: from.at });
  expect(undoAsk("sys/mandates/x", from, 7)).toEqual({ mandate: "sys/mandates/x", since: from.at, yes: true, saw: 7 });
  const one = { key: "shop/tea", version: 2 };
  const said = { commit: 8, done: true, back: [one], kept: [], rests: [], upto: 7 };
  expect(resultOf({ ...said, later: [one] })).toEqual({ is: "done", back: 1, later: 1 });
  expect(resultOf({ ...said, done: false })).toEqual({ is: "again" });
  expect(resultOf({ ...said, done: false, back: [] })).toEqual({ is: "nothing" });
});

test("the end of a trail names who gave the mandate", () => {
  const way = { key: "shop/tea", version: 2, sources: [], by: {}, at: "", checks: [], mandate: { key: "sys/mandates/x", version: 1 }, given_by: "people/ana" };
  expect(givenBy({ ...way, given_at: new Date(at(20, 8)).toISOString() }, NOW)).toBe("Ana gave the mandate today");
  expect(givenBy({ ...way, given_at: new Date(at(1)).toISOString() }, NOW)).toBe("Ana gave the mandate on 1 June");
  expect(givenBy(way, NOW)).toBe("Ana gave the mandate");
});
