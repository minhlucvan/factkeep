import { expect, test } from "vitest";

import type { TaskLine } from "../../client/shapes.ts";
import { byPage, byPerson, columnName, dayName, doerOf, isUnnamed, mayMove, movesOf, standsOf, underOf, waitsFor, whereIs } from "./people.ts";

const line = (more: Partial<TaskLine> = {}): TaskLine => ({ key: "sys/tasks/1", version: 1, title: "Weigh the peas", state: "open", asked_by: "people/ana", changed_at: "2026-12-29T09:00:00Z", ...more });
const ana = { name: "people/ana", role: "work" } as const;

/// Scenario: web-frame: Tasks by person, by page and as a board
test("a server of before says it in other words, and the app reads them the same", () => {
  expect(whereIs(line({ is: "in_work" }))).toBe("in_work");
  expect(whereIs(line())).toBe("to_do");
  expect(whereIs(line({ state: { claimed: { by: "agents/stock", instance: "a", until: "2026-12-29T10:00:00Z" } } }))).toBe("in_work");
  expect(whereIs(line({ state: { waiting: "Which peas?" } }))).toBe("waits");
  expect(whereIs(line({ state: "done", decide: [{ key: "a", version: 1 }] }))).toBe("waits");
  expect(whereIs(line({ state: "done" }))).toBe("done");
  expect(whereIs(line({ state: { dropped: "Too late" } }))).toBe("dropped");
});

test("this person stands first, and what is for nobody yet last", () => {
  const all = [line({ key: "1" }), line({ key: "2", for: "people/tom" }), line({ key: "3", for: "agents/stock" }), line({ key: "4", for: "people/ana" })];
  expect(byPerson(all, "people/ana").map(({ name, lines }) => [name, lines.map(({ key }) => key)])).toEqual([["You", ["4"]], ["stock", ["3"]], ["Tom", ["2"]], ["Nobody yet", ["1"]]]);
});

test("nobody has it only as long as nobody took it", () => {
  expect(isUnnamed(line())).toBe(false);
  expect(isUnnamed(line({ is: "in_work", state: { claimed: { by: "agents/stock", instance: "a", until: "2026-12-29T10:00:00Z" } } }))).toBe(false);
  // Whoever had it last did it, as soon as it waits or is over.
  expect(doerOf(line({ is: "done", state: "done", held_by: "agents/penna" }))).toBe("agents/penna");
  expect(doerOf(line({ is: "waits", state: "done", for: "agents/stock", held_by: "agents/penna" }))).toBe("agents/penna");
  expect(doerOf(line({ held_by: "agents/penna" })), "it was given back, and anybody can take it").toBeNull();
  expect(byPerson([line({ is: "done", state: "done", held_by: "agents/penna" })], "people/ana").map(({ name }) => name)).toEqual(["penna"]);
  expect(isUnnamed(line({ is: "waits", state: { waiting: "Which peas?" } }))).toBe(true);
  expect(isUnnamed(line({ is: "done", state: "done" }))).toBe(true);
  expect(isUnnamed(line({ is: "done", state: "done", for: "people/ana" }))).toBe(false);
});

test("by page, what stands on none comes last", () => {
  const all = [line({ key: "1" }), line({ key: "2", page: "trials" }), line({ key: "3", page: "trials/week-48" }), line({ key: "4", page: "trials" })];
  expect(byPage(all).map(({ page, lines }) => [page, lines.length])).toEqual([["trials", 2], ["trials/week-48", 1], [null, 1]]);
});

/// Scenario: web-frame: Moving a task
test("one moves what is one's own, and nobody moves what an agent works on or what waits for a yes", () => {
  expect(mayMove(line({ for: "people/ana" }), ana)).toBe(true);
  expect(mayMove(line({ asked_by: "people/tom" }), ana)).toBe(true);
  expect(mayMove(line({ asked_by: "people/tom", for: "people/tom" }), ana)).toBe(false);
  expect(mayMove(line({ asked_by: "people/tom", for: "people/tom" }), { ...ana, role: "approve" })).toBe(true);
  expect(mayMove(line(), { ...ana, role: "read" })).toBe(false);
  const held = line({ is: "in_work", state: { claimed: { by: "agents/stock", instance: "a", until: "2026-12-29T10:00:00Z" } } });
  expect(movesOf(held, ana)).toEqual(["dropped"]);
  // What it gave waits for a yes, so the yes or the no moves it. A question can be dropped.
  expect(movesOf(line({ is: "waits", state: "done" }), ana)).toEqual([]);
  expect(movesOf(line({ is: "waits", state: { waiting: "Which peas?" } }), ana)).toEqual(["dropped"]);
  // An agent begins its own.
  expect(movesOf(line({ for: "agents/stock" }), ana)).toEqual(["done", "dropped"]);
  expect(movesOf(line(), ana)).toEqual(["in_work", "done", "dropped"]);
});

/// Scenario: work-pages: Taken back
test("what was handed over as a page can be taken back, also while an agent works on it", () => {
  const paged = { own_page: "peas" };
  expect(movesOf(line(paged), ana)).toEqual(["writing", "in_work", "done", "dropped"]);
  expect(movesOf(line({ ...paged, is: "in_work", state: { claimed: { by: "agents/stock", instance: "a", until: "2026-12-29T10:00:00Z" } } }), ana)).toEqual(["writing", "dropped"]);
  expect(movesOf(line({ ...paged, writing: true }), ana), "handing over names a version, so no list does it").toEqual(["in_work", "done", "dropped"]);
  expect(whereIs(line({ writing: true })), "it stands on the board with what is to do").toBe("to_do");
  expect(standsOf(line({ writing: true }))).toBe("writing");
  expect(standsOf(line({ writing: true, is: "in_work" }))).toBe("in_work");
});

test("below its title stand the page and whoever asked, but not what the list says already", () => {
  const one = line({ page: "trials", asked_by: "people/tom", for: "people/ana" });
  expect(underOf(one, "people/ana", (key) => (key === "trials" ? "Trials" : key))).toBe("Trials, asked by Tom");
  expect(underOf({ ...one, asked_by: "people/ana" }, "people/ana", () => "Trials", "trials")).toBe("");
  // Where it may write, if that is another place.
  expect(underOf({ ...one, state: "open", blocked_by: ["sys/tasks/a", "sys/tasks/b"] }, "people/ana", () => "Trials")).toBe("begins after 2 other tasks, Trials, asked by Tom");
  expect(underOf({ ...one, scope: "trials" }, "people/ana", () => "Trials")).toBe("Trials, asked by Tom");
  expect(underOf({ ...one, scope: "prices/energy" }, "people/ana", () => "Trials")).toBe("Trials, in Prices / Energy, asked by Tom");
});

test("a day reads as people say it, wherever the browser is", () => {
  expect(dayName("2026-12-31")).toBe("Thu 31 Dec");
  expect(dayName("2027-01-08")).toBe("Fri 8 Jan");
});

test("the board has one column for all that waits for a person, and each card says for what", () => {
  const line = (more: object) => ({ key: "sys/tasks/1", title: "Letter", state: { waiting: "1. Red?\n2. Blue?" }, is: "waits", ...more }) as unknown as TaskLine;
  expect(columnName("waits")).toBe("Waits for you");
  expect(columnName("done")).toBe("Done");
  expect(waitsFor(line({ asks: 2 }))).toBe("2 questions");
  expect(waitsFor(line({ asks: 1 }))).toBe("1 question");
  expect(waitsFor(line({ state: { waiting: "Which year?" } }))).toBe("1 question");
  expect(waitsFor(line({ state: "done", decide: [{ key: "a", version: 1 }] }))).toBe("A yes");
  expect(waitsFor(line({ thrown_away: true }))).toBe("Page in the trash");
  expect(waitsFor(line({ is: "in_work" }))).toBeUndefined();
});
