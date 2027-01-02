import { expect, test } from "vitest";

import type { Alike, Graph, NeedsYes, PastDay, Today, WaitingOne } from "../../client/shapes.ts";
import { whatIsShown } from "../deciding.tsx";
import { asksOf, waitsForMe } from "../waits.ts";
import { allThatWaits, allIsNew, besideWork, changeInShort, countOf, dayBefore, daysFrom, doneToday, doubtsBeside, fromElse, greeting, isElsewhere, laterDays, nextOf, oldAlready, oldPages, pastRows, reasonOnce, tasksOn, topOf, trashAsked, valuesBeside, type Choice, hidesMore, inRow, valueRead, withoutSaid } from "./going.ts";
import { askedIn, asksIn, missesIn } from "../words.ts";
import { inSentences, saysOfAsk, yesRow } from "./rows.ts";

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
  // Its line says already that somebody asks.
  expect(allThatWaits(day, true)[1]?.tag).toBeUndefined();
});

/// Scenario: task-plans: Nobody takes it
test("what nobody took is no question, and asks for no answer", () => {
  const [asks] = day.questions!.list;
  const left = { ...asks!, state: { waiting: "Nobody took it for an hour" }, nobody_took: true };
  const [one] = allThatWaits({ ...day, questions: few(left) } as Today, false);
  expect(one).toMatchObject({ id: "sys/tasks/1", is: "ask" });
  expect(one?.tag).toBeUndefined();
  expect(saysOfAsk(asks!)).toBe("reporter asks you something");
  expect(saysOfAsk({ ...asks!, asks: 4 })).toBe("reporter asks you 4 questions");
  // Scenario: work-pages: The page of the work is thrown away
  const away = { ...asks!, state: { waiting: "its page was thrown away: bring it back from the trash, or drop the work" }, thrown_away: true };
  expect(saysOfAsk(away)).toBe("Its page was thrown away");
  expect(allThatWaits({ questions: { list: [away], total: 1 } } as never, true)[0]?.tag, "no answer helps").toBeUndefined();
  expect([askedIn(away), asksIn(away), missesIn(away)]).toEqual([undefined, undefined, "Its page was thrown away: bring it back from the trash, or drop the work."]);
  expect(saysOfAsk(left)).toBe("reporter has not taken it for an hour");
  expect(saysOfAsk({ ...left, for: null })).toBe("Nobody took it for an hour. It can still be taken");
});

test("whoever may not say yes sees nothing that waits for one", () => {
  expect(allThatWaits(day, false).map(({ id }) => id)).toEqual(["sys/tasks/1"]);
});

/// Scenario: web-frame: Small changes with a tick each
test("small changes of one kind are one thing, and only with what still waits in the version that was shown", () => {
  const counts = [yes("sencha", "2026-12-29T05:00:00Z"), yes("assam", "2026-12-29T09:00:00Z"), yes("mao", "2026-12-29T03:00:00Z")];
  const waits = { ...day, yes: few(...counts, yes("old", "2026-12-29T04:00:00Z")) } as unknown as Today;
  const group = (...of: object[]) => [{ by: "agents/stock", properties: ["Stock"], of }] as unknown as Alike[];
  const all = allThatWaits(waits, true, undefined, group(...counts));
  // It stands where the newest of them would.
  expect(all.map(({ is, id }) => (is === "alike" ? is : id))).toEqual(["odd", "sys/tasks/1", "alike", "old"]);
  expect(countOf(all)).toBe(6);
  // One that has a newer version, or that somebody decided on, is in no group, and one alone is no group.
  const newer = group({ ...counts[0], version: 3 }, ...counts.slice(1));
  expect(allThatWaits(waits, true, undefined, newer).filter(({ is }) => is === "yes").map(({ id }) => id)).toEqual(["odd", "sencha", "old"]);
  expect(allThatWaits(waits, true, undefined, group(counts[0] ?? {}, { ...counts[1], key: "gone" })).some(({ is }) => is === "alike")).toBe(false);
  // With another version the group is another one, so nobody goes on with what they did not see.
  expect(all[2]?.id).toBe("alike sencha@2 assam@2 mao@2");
  // They are in no other line of Today either.
  expect(doubtsBeside([{ key: "mao", version: 2, because: { key: "prices/tips/ask", version: 1 } }], all)).toEqual([]);
});

/// Scenario: web-frame: What waits for an answer
test("words that name this person and pages that an agent would make are in the number too", () => {
  const more = { ...day, mentions: [{}], mentions_total: 3, briefs: [{}] } as unknown as Today;
  expect(asksOf(more)).toBe(4);
  expect(waitsForMe(more, true)).toBe(waitsForMe(day, true) + 4);
  expect(asksOf({})).toBe(0);
});

/// Scenario: web-frame: All that is counted is gone through
test("a comment and the pages that an agent would make are gone through too, after the rest", () => {
  const mentions = [{ thread: "sys/reviews/plan/c1", page: { key: "plan", version: 2 }, by: "people/ines", at: "2026-12-29T09:00:00Z", text: "@Ana two more?" }];
  const briefs = [{ brief: "sys/tasks/51d0", text: "An open day", place: "open-day", for: "agents/reporter", pages: [] }];
  const more = { ...day, mentions, briefs } as unknown as Today;
  for (const decides of [true, false]) {
    const all = allThatWaits(more, decides);
    expect(all.slice(-2).map(({ is, id }) => [is, id])).toEqual([["brief", "sys/tasks/51d0"], ["talk", "sys/reviews/plan/c1"]]);
    // The number at the side, the one above the list and the way through it are the same.
    expect(countOf(all)).toBe(waitsForMe(more, decides));
  }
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
  expect(valuesBeside({ person: { facts: [{ key: "prices/tips/ask", version: 1 }, { key: "rent", version: 1 }], facts_total: 2, tips_total: 1 } }, [], [])).toEqual({ list: [{ key: "rent", version: 1 }], total: 1, tips: 1 });
  // Only the oldest are listed, and what an agent learned is new. It is told all the same, and is still no value.
  expect(valuesBeside({ person: { facts, facts_total: 30, tips_total: 2 } }, [], [])).toEqual({ list: facts, total: 28, tips: 2 });
  expect(valuesBeside({}, [], [])).toEqual({ list: [], total: 0, tips: 0 });
  // One that had a yes before is told in another line, also if it is not among the oldest.
  expect(valuesBeside({ person: { facts, facts_total: 30 } }, [], [], [{ key: "rent" }, { key: "newer" }])).toMatchObject({ list: facts.slice(0, 2), total: 28 });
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

/// Scenario: web-frame: A task for today
test("a task that this person took for a day stands on that day, and keeps its own last day", () => {
  const task = (key: string, until?: string) => ({ key, until }) as never;
  const mine = { this_week: [task("1", "2026-12-31")], later: [task("2")], days: [{ task: "1", day: "2026-12-29" }, { task: "2", day: "2026-12-30" }] };
  expect(["2026-12-29", "2026-12-30", "2026-12-31"].map((day) => tasksOn(mine, day).map(({ key }) => key))).toEqual([["1"], ["2"], ["1"]]);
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
  expect(changeInShort({ before: 1, changes: [{ before: "Old", after: "New" }], more: 0 })).toBe("Other words");
  // The name and the unit are those that the page shows.
  const stock = { property: "stock", called: "Grams left", type: "number", unit: "g" };
  expect(changeInShort({ before: 1, changes: [{ ...stock, before: "310", after: "140" }], more: 0 })).toBe("310 → 140\u00a0g");
  expect(changeInShort({ before: 1, changes: [{ ...stock, after: "140" }], more: 0 })).toBe("Grams left: 140\u00a0g");
  expect(changeInShort({ before: 1, changes: [{ ...stock, before: "310" }], more: 0 })).toBe("Grams left goes away");
  expect([valueRead("310", stock), valueRead("true", { type: "check" }), valueRead(undefined, stock)]).toEqual(["310\u00a0g", "Yes", undefined]);
  expect(changeInShort({ before: 1, changes: [{ property: "price", called: "price", after: "13.20" }], more: 0 })).toBe("Price: 13.20");
  expect(changeInShort({ before: 1, changes: [{ property: "Notes", before: "a".repeat(80), after: "b" }], more: 0 })).toBe("Notes is another");
});

/// Scenario: web-frame: A page that nobody approved was changed
test("only what was not there before is a new page", () => {
  const key = "teas/zhu";
  expect(allIsNew({ key, version: 1 })).toBe("All of it is new.");
  expect(allIsNew({ key, version: 2 })).toBe("This page was there before, but no earlier version of it is approved. So a yes is for all of it.");
  // A draft that went back and came again is no page yet, also if it has no place to go to.
  for (const draft of [{ key: "sys/drafts/a/1", place: "reports/may" }, { key: "sys/drafts/a/1" }]) expect(allIsNew({ ...draft, version: 3 })).toBe("All of it is new.");
});

/// Scenario: work-pages: An agent throws the page away
test("a question about the trash says why the page needs a yes for that", () => {
  expect(trashAsked({ asks: "trash", before: 2 })).toBe("A person approved this page. With a yes it goes to the trash, and with a no it stays.");
  expect(trashAsked({ asks: "trash" })).toBe("A person handed this page over as work. With a yes it goes to the trash, and with a no it stays.");
  expect(trashAsked({ asks: "back" })).toBe("A person put this page into the trash. With a yes it comes back, and with a no it stays there.");
});

const ONE: NeedsYes = { kind: "page", key: "teas/zhu", version: 2, title: "Zhu", by: "agents/writer", at: "2026-12-29T09:00:00Z" };
const DRAFT = { kind: "result", key: "sys/drafts/a/1", version: 1, place: "trials/2026/week-48" } as const;
const rowOf = (own: Partial<NeedsYes>, more?: Partial<WaitingOne>) => {
  const thing = { ...ONE, ...own };
  return inRow(inSentences(yesRow(thing, "people/ana").says), more && { ...thing, more: 0, reaches_total: 0, ...more });
};
const CHANGED = { before: 1, changes: [{ property: "Stock", before: "340", after: "310" }] };

/// Scenario: web-frame: A row keeps its reason
test.each<[string, Partial<NeedsYes>, string]>([
  ["a draft", DRAFT, "writer finished it. It goes to Trials / 2026 / Week 48"],
  ["a draft that stays with its work", { ...DRAFT, version: 2, place: null }, "writer finished it"],
  ["a result that is a new page", { kind: "result", version: 1 }, "writer finished it, a new page"],
  ["a result in a page that was there", { kind: "result" }, "writer finished it, and changed the page"],
  ["what a mandate stopped", { kind: "stopped", why: "it moved by 40 percent, and 20 percent is the limit" }, "writer changed it, and it waits: it moved by 40 percent, and 20 percent is the limit"],
  ["a rule", { kind: "rule", version: 1 }, "writer wrote this for all agents. Is it right?"],
  ["a playbook", { kind: "playbook", version: 1 }, "writer wrote this playbook"],
  ["a page", {}, "writer changed it after a yes"],
  ["a page of a folder", { folder: "sys/folders/shop" }, "It changed in the folder shop, after a yes"],
])("the row of %s keeps its reason when the details come, and a change is only added", (_, own, says) => {
  expect(rowOf(own)).toBe(says);
  // Without an approved version there is nothing to add.
  expect(rowOf(own, {})).toBe(says);
  expect(rowOf(own, CHANGED)).toBe(`${says}${says.endsWith("?") ? "" : "."} 340 → 310`);
});

test("the row of a page from the trash says that, and nothing of its words", () => {
  for (const own of [{ trashed: true }, { trashed: true, folder: "sys/folders/shop" }]) expect(rowOf(own, CHANGED)).toBe(rowOf(own));
});

test("the row of a page whose steps and text wait has both reasons, as sentences", () => {
  expect(rowOf({ kind: "steps", key: "sys/steps/f1-a", text: ONE } as Partial<NeedsYes>)).toBe("New steps were read from the text. Are they right? writer changed it after a yes");
});

test("what allows something is decided where all of it stands", () => {
  expect((["agent", "folder", "mandate", "steps", "check", "plan"] as const).every((kind) => isElsewhere({ kind }))).toBe(true);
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

/// Scenario: web-frame: All that a yes covers stands before it
test("what the short changes do not say is shown", () => {
  const one = { property: "Stock", before: "42", after: "40" };
  const nothing = { left_out: [] };
  expect(hidesMore({ changes: [one], more: 0 }, nothing)).toBe(false);
  expect(hidesMore({ changes: [one], more: 2 }, nothing)).toBe(true);
  expect(hidesMore({ changes: [], more: 0 }, nothing)).toBe(true);
  // Where a link leads stands only in the source.
  expect(hidesMore({ changes: [one], more: 0 }, { source: { lines: [{ shape: "paragraph", text: "x", marks: [] }], total: 1 } as never })).toBe(true);
  expect(hidesMore({ changes: [one], more: 0 }, { left_out: ["<b>"] })).toBe(true);
  const also = (name: string) => withoutSaid({ also: [{ name, was: "a", now: "b" }] });
  expect([also("known by"), also("due")].map((it) => hidesMore({ changes: [one], more: 0 }, it))).toEqual([false, true]);
});

/// Scenario: decide-today: Only a tip lies there
test("Today is calm only when it is known that nothing lies there", () => {
  const nothing = { all: 0, doubts: 0, tips: 0, isKnown: true };
  expect(topOf(nothing)).toBe("calm");
  expect(topOf({ ...nothing, tips: 1 }), "a tip has its own line").toBe("quiet");
  expect(topOf({ ...nothing, doubts: 1 }), "a doubt has its own part").toBe("quiet");
  expect(topOf({ ...nothing, changed: 1 }), "a value that changed after a yes has its own line").toBe("quiet");
  expect(topOf({ ...nothing, isKnown: false }), "a tip can still come").toBe("unknown");
  for (const more of [{}, { tips: 1 }, { doubts: 1 }, { isKnown: false }]) expect(topOf({ ...nothing, all: 2, ...more })).toBe("waits");
});

/// Scenario: web-frame: Pages that went out of date
test("a page that went out of date is told to whoever approved it, and to nobody else", () => {
  const thing = (key: string, more: object = {}) => ({ key, title: key, kind: "page", place: "a", standing: "approved", out_of_date: true, ...more });
  const things = [thing("orders/spring"), thing("orders/autumn"), thing("notes/fresh", { out_of_date: undefined }), thing("prices/milk", { kind: "value" }), thing("people/ana", { kind: "person" }), thing("people/ben", { kind: "person" })];
  const approved = (from: number, to: number) => ({ from, to, kind: "approved" });
  const graph = { things, lines: [approved(0, 4), approved(1, 5), approved(2, 4), approved(3, 4), { from: 1, to: 4, kind: "made" }], total: 6, complete: true, upto: 1 } as unknown as Graph;
  expect(oldPages(graph, "people/ana").map(({ key }) => key)).toEqual(["orders/spring"]);
  expect(oldPages(graph, "people/ben").map(({ key }) => key)).toEqual(["orders/autumn"]);
  expect(oldPages({ ...graph, things: [], lines: [] }, "people/ana")).toEqual([]);
});

/// Scenario: web-frame: Why something waits
test("what happened is no reason, so without one there is none", () => {
  expect(reasonOnce(undefined, undefined)).toBeUndefined();
  expect(reasonOnce("The scale was wet.", undefined)).toBe("The scale was wet.");
  expect(reasonOnce(undefined, "it moved by 40 percent")).toBe("It moved by 40 percent.");
});

/// Scenario: web-frame: What a change has reached already
test("a page that rests on the version before is out of date already, and no yes makes it so", () => {
  expect(oldAlready(0)).toBe("");
  expect(oldAlready(1)).toBe("It is out of date already, because it rests on an older version.");
  expect(oldAlready(3)).toBe("They are out of date already, because they rest on an older version.");
});

/// Scenario: web-frame: A link in what changes
test("a link in what changes is told by the name of its page, and says so if its own words are others", () => {
  const link = (after: string) => changeInShort({ before: 1, changes: [{ property: "Supplier", before: "[[Hillfoot]]", after }], more: 0 });
  expect(link("[[suppliers/ardent-cells]]")).toBe("Hillfoot → Ardent cells");
  expect(link("[[suppliers/ardent-cells|Hillfoot]]")).toBe("Hillfoot → Hillfoot (Ardent cells)");
});

test("a page is not named twice, once as what it came from and once as what it rests on", () => {
  const [letters, fair] = [{ key: "handbook/letters", version: 1 }, { key: "fairs/spring", version: 2 }];
  const review = { sources: { a: letters } } as unknown as Parameters<typeof fromElse>[1];
  expect(fromElse([letters, fair], review)).toEqual([fair]);
  expect(fromElse([letters], undefined)).toEqual([letters]);
});

test("the page of its own work is no news in what a yes covers, unless it changed since", () => {
  const review = (moved: boolean) => ({ sources: { a: { key: "fairs/letter", version: 1 }, b: { key: "handbook/letters", version: 2 } }, sources_total: 5, moved: moved ? ["fairs/letter"] : [] }) as unknown as Parameters<typeof besideWork>[0];
  expect(besideWork(review(false), "fairs/letter")).toMatchObject({ sources: { b: { key: "handbook/letters" } }, sources_total: 4 });
  expect(Object.keys(besideWork(review(true), "fairs/letter").sources)).toEqual(["a", "b"]);
  expect(Object.keys(besideWork(review(false), undefined).sources)).toEqual(["a", "b"]);
});
