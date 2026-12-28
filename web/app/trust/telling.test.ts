import { expect, test } from "vitest";

import type { MandateCheck, MandateInWords, MandateLine } from "../../client/shapes.ts";
import { whatMoved } from "../journal/index.tsx";
import { besides, checkName, dayTyped, daysToPick, didSoFar, exampleDay, givenBy, howItWent, inWords, noGiver, pausedBy, resultOf, signOf, timeFrom, undoAsk, untilWords, whyInWords } from "./telling.ts";

const at = (day: number, hour = 10) => new Date(2026, 5, day, hour).getTime();
const NOW = at(20);
const line = (own: Partial<MandateLine>): MandateLine => ({ mandate: "mandates/tea-prices", title: "Tea prices", approved: 1, over: false, today: 0, accepted: 0, stopped: 0, corrected: 0, of_last: 0, says: { until: "2026-06-30", covers: {} }, ...own });

test("a list tells what one did and until when", () => {
  expect(didSoFar(line({ accepted: 1064, stopped: 6 }))).toBe("1,064 accepted, 6 left to you");
  expect(didSoFar(line({}))).toBe("0 accepted, none left to you");
  expect(untilWords(line({ over: true }))).toBe("It is over");
  expect(untilWords(line({}))).toMatch(/^until .*30/);
});

test("few corrections stand beside how many were looked at", () => {
  const went = { ...line({ accepted: 64, today: 2, stopped: 6, corrected: 1, of_last: 50 }), sample: 11, looked: 0 };
  expect(howItWent(went)).toBe("64 accepted, 2 of them today. 6 left to you. People corrected 1 of the last 50. After 3 it pauses by itself. 11 picked for you to check if you like, none checked.");
  expect(howItWent({ ...line({}), sample: 0, looked: 0 })).toBe("0 accepted. None left to you.");
});

test("who paused it is a person or the mandate itself", () => {
  const paused = { at: new Date(at(20, 8)).toISOString(), why: "" };
  expect(pausedBy({ ...paused, by: "people/ana" }, "people/ana", NOW)).toBe("by you, today");
  expect(pausedBy({ ...paused, by: "people/ben", at: new Date(at(19)).toISOString() }, "people/ana", NOW)).toMatch(/^by Ben, yesterday$/);
  expect(pausedBy({ ...paused, by: null }, "people/ana", NOW)).toBe("by itself, after corrections, today");
});

test("a time of today has its hour", () => {
  expect(timeFrom(at(20, 9), NOW)).toBe("today, 09:00");
  expect(timeFrom(at(19, 9), NOW)).toBe("yesterday");
});

test("a sentence keeps its places in plain words", () => {
  expect(inWords([{ text: "Changes in " }, { place: "shop/market" }, { text: "." }], { "shop/market": "The market" })).toBe("Changes in The market.");
  expect(checkName("moves-at-most")).toBe("Changes only a little");
  expect(whyInWords("it quotes `buying/suppliers/hill-farm`")).toBe("quoted from Hill farm");
  expect(whyInWords("it moves from `4` to 5")).toBe("it moves from `4` to 5");
  expect([signOf("Changes only a little"), signOf(undefined), signOf("Something new")]).toEqual(["number", "doc", "ask"]);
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
  expect(undoAsk("mandates/x", from)).toEqual({ mandate: "mandates/x", since: from.at });
  expect(undoAsk("mandates/x", from, 7)).toEqual({ mandate: "mandates/x", since: from.at, yes: true, saw: 7 });
  const one = { key: "shop/tea", version: 2 };
  const said = { commit: 8, done: true, back: [one], kept: [], rests: [], upto: 7 };
  expect(resultOf({ ...said, later: [one] })).toEqual({ is: "done", back: 1, later: 1 });
  expect(resultOf({ ...said, done: false })).toEqual({ is: "again" });
  expect(resultOf({ ...said, done: false, back: [] })).toEqual({ is: "nothing" });
});

test("the end of a trail names who gave the mandate", () => {
  const way = { key: "shop/tea", version: 2, sources: [], by: {}, at: "", checks: [], mandate: { key: "mandates/x", version: 1 }, given_by: "people/ana" };
  expect(givenBy({ ...way, given_at: new Date(at(20, 8)).toISOString() }, NOW)).toBe("Ana gave the mandate today");
  expect(givenBy({ ...way, given_at: new Date(at(1)).toISOString() }, NOW)).toBe("Ana gave the mandate on 1 June");
  expect(givenBy(way, NOW)).toBe("Ana gave the mandate");
});

test("a yes names each check that goes or comes, and other words", () => {
  const check = (name: string, text: string): MandateCheck => ({ name, says: [{ text }] });
  const [few, only] = [check("Changes only a little", "By at most 20 percent"), check("Only new pages", "It replaces nothing")];
  const version = (checks: MandateCheck[], text: string): MandateInWords => ({ version: 1, title: "Tea", words: [], checks, about: { text, by: {} } });
  expect(besides(version([few, only], "Why."), version([few], "Why."))).toEqual({ gone: [only], come: [], isOtherText: false });
  expect(besides(version([few], "Why."), version([only, few], "Any price."))).toEqual({ gone: [], come: [only], isOtherText: true });
  // The same check twice is one more, and another limit is one that goes and one that comes.
  const less = check("Changes only a little", "By at most 5 percent");
  expect(besides(version([few], "Why."), version([few, few], "Why.")).come).toEqual([few]);
  expect(besides(version([less], "Why."), version([few], "Why."))).toEqual({ gone: [less], come: [few], isOtherText: false });
});

test("one that stopped with the right of who gave it says who that was", () => {
  const stopped = line({ given_by: "people/ben", without_giver: "`people/ben` gave it, and may no longer approve", waits: 1 });
  expect(noGiver(stopped, "people/ana")).toBe("Ben gave it, and may no longer approve or could not for a time since");
  expect(noGiver(stopped, "people/ben")).toBe("You gave it, and could not approve for a time since");
  // Nobody can tell now, so no yes would help.
  const { waits: _, ...unsure } = line({ given_by: "people/ben", without_giver: "nobody can tell whether `people/ben` may still approve" });
  expect(noGiver(unsure, "people/ana")).toBe("Nobody can tell whether Ben may still approve");
});
