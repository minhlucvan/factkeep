import { expect, test } from "vitest";

import type { PastDay, Today, Undecided } from "../../client/shapes.ts";
import { whatIsShown } from "../deciding.tsx";
import { allThatWaits, changeInShort, dayBefore, daysFrom, doneToday, doubtsBeside, greeting, isElsewhere, laterDays, nextOf, pastRows, reasonOnce, tasksOn, valuesBeside, type Choice } from "./going.ts";

const yes = (key: string, at: string, more: object = {}) => ({ kind: "page", key, version: 2, title: key, by: "agents/penna", at, ...more });
const few = <One>(...list: One[]) => ({ list, total: list.length, complete: true });
const day = {
  yes: few(yes("old", "2026-12-29T04:00:00Z"), yes("new", "2026-12-29T08:00:00Z")),
  stopped: few(yes("odd", "2026-12-29T02:00:00Z", { kind: "stopped", why: "It is far below last year" })),
  questions: few({ key: "sys/tasks/1", version: 3, title: "Week 48", state: { waiting: "Leave the peas out?" }, asked_by: "people/ana", for: "agents/reporter", changed_at: "2026-12-29T06:00:00Z" }),
  upto: 1,
  complete: true,
} as unknown as Today;

/// Scenario: web-frame: Going through what waits
test("what is unusual and what holds up others stands first, then the rest by its age", () => {
  expect(allThatWaits(day, true).map(({ id }) => id)).toEqual(["odd", "sys/tasks/1", "new", "old"]);
  expect(allThatWaits(day, true)[0]?.tag).toBe("Look closely");
  expect(allThatWaits(day, true)[1]?.tag).toBe("Waits for your answer");
});

test("whoever may not say yes sees nothing that waits for one", () => {
  expect(allThatWaits(day, false).map(({ id }) => id)).toEqual(["sys/tasks/1"]);
});

/// Scenario: web-frame: A result in doubt comes back
test("a result in doubt is told of once, and not where its yes waits anyway", () => {
  const because = { key: "prices/tips/ask", version: 1 };
  const doubted = [{ key: "new", version: 1, because }, { key: "new", version: 2, because }, { key: "far", version: 1, because }];
  expect(doubtsBeside(doubted, allThatWaits(day, true)).map(({ key, version }) => `${key}@${version}`)).toEqual(["new@1", "far@1"]);
});

/// Scenario: web-frame: A value that nobody decided on
test("values that nobody decided on are counted without those that stand above", () => {
  const facts = ["old", "far", "rent"].map((key) => ({ key, version: 1 }));
  const doubts = [{ key: "far", version: 1, because: { key: "prices/tips/ask", version: 1 } }];
  expect(valuesBeside({ person: { facts, facts_total: 30 } }, doubts, allThatWaits(day, true))).toEqual({ list: [{ key: "rent", version: 1 }], total: 28, tips: 0 });
  // What an agent learned is read among the tips, and is no value.
  expect(valuesBeside({ person: { facts: [{ key: "prices/tips/ask", version: 1 }, { key: "rent", version: 1 }], facts_total: 2 } } as Undecided, [], [])).toEqual({ list: [{ key: "rent", version: 1 }], total: 1, tips: 1 });
  expect(valuesBeside({}, [], [])).toEqual({ list: [], total: 0, tips: 0 });
});

test("after each answer the next one that is open comes, and then it is over", () => {
  const ids = ["a", "b", "c"];
  expect(nextOf(ids, "a", new Map<string, Choice>())).toBe("b");
  expect(nextOf(ids, "c", new Map([["c", "yes"]]))).toBe("a");
  expect(nextOf(ids, "a", new Map([["b", "yes"]]))).toBe("c");
  expect(nextOf(ids, "a", new Map([["a", "yes"], ["b", "yes"], ["c", "no"]]))).toBeUndefined();
});

/// Scenario: web-frame: A newer version comes while someone reads
test("a yes is for the version that was shown, and a newer one is told of", () => {
  const [first, newer] = [{ key: "a", version: 2 }, { key: "a", version: 3 }];
  expect(whatIsShown(undefined, first)).toEqual({ shown: first, isOlder: false });
  expect(whatIsShown(first, newer)).toEqual({ shown: first, isOlder: true });
  // The same version again can bring more, such as another page that rests on it.
  const again = { ...first, reaches_total: 1 };
  expect(whatIsShown(first, again)).toEqual({ shown: again, isOlder: false });
  expect(whatIsShown(first, undefined)).toEqual({ shown: first, isOlder: false });
});

/// Scenario: web-frame: The days of a week
test("the line of days begins today, and each knows the tasks that end on it", () => {
  const days = daysFrom(new Date(2026, 11, 29, 23, 30));
  expect(days.map(({ id }) => id)).toEqual(["2026-12-29", "2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02", "2027-01-03", "2027-01-04"]);
  expect(days[0]).toMatchObject({ short: "Tue", number: "29", long: "Tuesday 29 December" });
  const task = (key: string, until?: string) => ({ key, until }) as never;
  expect(tasksOn({ this_week: [task("1", "2026-12-31")], later: [task("2"), task("3", "2027-01-04")] }, "2026-12-31").map(({ key }) => key)).toEqual(["1"]);
});

test("of what is done, only that of today stands in the day", () => {
  const done = (key: string, changed_at: string) => ({ key, changed_at }) as never;
  const now = new Date(2026, 11, 29, 9);
  expect(doneToday([done("1", new Date(2026, 11, 29, 8).toISOString()), done("2", new Date(2026, 11, 28, 23).toISOString())], now).map(({ key }) => key)).toEqual(["1"]);
});

test("one is greeted by the hour", () => {
  expect([8, 13, 20].map((hour) => greeting(hour, "Ana"))).toEqual(["Good morning, Ana", "Good afternoon, Ana", "Good evening, Ana"]);
});

/// Scenario: web-frame: Before and after stand in the row
test("a row says in short what a yes changes", () => {
  expect(changeInShort({ before: 1, changes: [{ property: "Germination", before: "88 %", after: "61 %" }], more: 0 })).toBe("88 % → 61 %");
  expect(changeInShort({ before: 1, changes: [{ property: "Germination", before: "88 %", after: "61 %" }, { after: "New words" }], more: 2 })).toBe("88 % → 61 %, and 3 more");
  expect(changeInShort({ before: 1, changes: [{ before: "Old", after: "New" }], more: 0 })).toBe("other words");
  expect(changeInShort({ before: 1, changes: [{ property: "Notes", before: "a".repeat(80), after: "b" }], more: 0 })).toBe("Notes is another");
  expect(changeInShort({ more: 0 })).toBe("a new page");
});

test("what allows something is decided where all of it stands", () => {
  expect((["agent", "folder", "mandate", "steps"] as const).every((kind) => isElsewhere({ kind }))).toBe(true);
  expect((["page", "result", "playbook", "stopped"] as const).some((kind) => isElsewhere({ kind }))).toBe(false);
});

test("a reason that both of them say stands there once", () => {
  const [short, long] = ["It is far below last year.", "From the test of today. It is far below last year, so I ask."];
  expect([reasonOnce(long, short), reasonOnce(short, long), reasonOnce(short, undefined)]).toEqual([long, long, short]);
  expect(reasonOnce("I weighed them.", short)).toBe("I weighed them. It is far below last year.");
});

/// Scenario: web-frame: Something is put aside until a day
test("later is tomorrow or the next Monday, each once", () => {
  expect(laterDays(new Date(2026, 11, 29, 23))).toEqual([{ name: "Tomorrow", until: "2026-12-30" }, { name: "Next week", until: "2027-01-04" }]);
  // On a Sunday both are the same day, and on a Monday the next one is a week away.
  expect(laterDays(new Date(2027, 0, 3))).toEqual([{ name: "Tomorrow", until: "2027-01-04" }]);
  expect(laterDays(new Date(2027, 0, 4))[1]).toEqual({ name: "Next week", until: "2027-01-11" });
});

/// Scenario: web-frame: The day before
test("the day before says what this person decided and what mandates did", () => {
  expect(dayBefore(new Date(2027, 0, 1, 8))).toMatchObject({ id: "2026-12-31", long: "Thursday 31 December" });
  const page = (key: string) => [{ key, version: 7 }];
  const past = {
    day: "2026-12-28",
    decided: [{ at: "2026-12-28T09:00:00Z", by: "people/ana", act: "did", title: "The launch", pages: page("shop/launch"), judged: "approved" }, { at: "2026-12-28T10:00:00Z", by: "people/ana", act: "did", title: "The price", pages: page("shop/price"), judged: "refused" }],
    decided_total: 2,
    finished: [{ at: "2026-12-28T11:00:00Z", by: "people/ana", act: "did", title: "Plan the sowing", task: "sys/tasks/2026-12-28-a/plan" }],
    finished_total: 1,
    without: [{ mandate: "mandates/tea", title: "Prices of tea", accepted: 1, some: [] }],
  } as unknown as PastDay;
  const { decided, finished, without } = pastRows(past);
  expect(decided.map(({ name, says, to }) => [name, says, to])).toEqual([["The launch", ["You said yes"], "/pages/shop/launch"], ["The price", ["You said no"], "/pages/shop/price"]]);
  expect(finished.map(({ name, to }) => [name, to])).toEqual([["Plan the sowing", "/t/2026-12-28-a/plan"]]);
  expect(without.map(({ name, says }) => [name, says])).toEqual([["Prices of tea", ["1 change done without asking you"]]]);
});
