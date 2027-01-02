import { expect, test } from "vitest";

import { give, type BoxShown, type WorkPage } from "../client/handed.ts";
import type { Page, TaskLine } from "../client/shapes.ts";
import { asked, hasPlan, isMarkedAtTasks, noteOn, seenIn, standsAtTasks, taskOfDraft, untrue, wants } from "./handed.ts";
import { askedIn, asksIn } from "./words.ts";

const ME = { name: "people/ana", role: "approve" } as const;
const at = "2026-12-30T08:00:00Z";
const line = (more: Partial<TaskLine> = {}) => ({ key: "sys/tasks/letter", version: 2, title: "Letter", state: "open", is: "to_do", asked_by: ME.name, own_page: "letter", changed_at: at, ...more }) as TaskLine;
const work = (more: Partial<WorkPage> = {}, own: Partial<TaskLine> = {}): WorkPage => ({ task: line(own), is: line(own).is!, writing: false, may_give: false, boxes_to_add: 0, ...more });
const order = { version: 3, by: ME.name, at };
const changed = { version: 4, by: "agents/penna", at };
const writing = { writing: true, may_give: true };
const seen = (is: boolean, saw: string) => ({ box: "", is, saw, by: "agents/penna", at });
const boxes: BoxShown[] = [
  { box: "It has a **date**", ticked: false },
  { box: "Between 120 and 170 words", ticked: false, seen: seen(true, "152 words") },
  { box: "No price in it", ticked: false, seen: seen(false, "It names 4 euros") },
];
const done = { is: "waits", state: "done", decide: [{ key: "a", version: 1 }] } as const;

/// Scenario: work-pages: Handed over
test("there is a line only while something is to be done", () => {
  expect(wants(work(writing), ME)).toBe("give");
  expect(wants(work(writing), ME, true), "without a word there is nothing to hand over").toBeUndefined();
  expect(wants(work({ order }), ME)).toBeUndefined();
  expect(wants(work({ writing: true }), ME), "who may not hand it over").toBeUndefined();
  expect(wants(work({ order }, { ...done, decide: [...done.decide] }), ME)).toBe("result");
  expect(wants(work({ order }, { is: "done", state: "done" }), ME)).toBeUndefined();
});

/// Scenario: work-pages: Somebody else writes an order into it
test("one more press is asked for only if somebody else wrote since, and the work is not over", () => {
  expect(wants(work({ order, changed, may_give: true }), ME)).toBe("again");
  expect(wants(work({ order, changed, may_give: true }, { is: "done", state: "done" }), ME)).toBeUndefined();
});

/// Scenario: work-pages: Ana does it herself
test("work that is mine is not handed over, and ends with one press", () => {
  expect(wants(work(writing, { for: ME.name }), ME)).toBe("mine");
  expect(wants(work(writing, { is: "in_work", for: ME.name }), ME)).toBe("mine");
  expect(wants(work(writing, { for: "people/tom" }), ME)).toBe("give");
});

/// Scenario: work-pages: The agent went through them
test("what an agent saw stands beside its box, and nothing stands there before it handed in", () => {
  const notes = seenIn(work({ boxes }));
  expect(noteOn("Between 120  and 170 words ", notes)).toEqual({ words: "152 words, penna", isBad: false });
  expect(noteOn("No price in it", notes)).toEqual({ words: "Not true: It names 4 euros, penna", isBad: true });
  expect(noteOn("It has a date", notes), "said nothing about it").toEqual({ words: "Nothing said about it", isBad: true });
  expect(noteOn("It has two dates", notes), "other words than those that it saw").toBeUndefined();
  expect(seenIn(work({ boxes: boxes.slice(0, 1) })).size).toBe(0);
  expect(seenIn(work({ boxes: boxes.slice(0, 1) }, { ...done, decide: [...done.decide] })).size, "a result came without a word about it").toBe(1);
});

/// Scenario: work-pages: One is not true
test("the box that is not true comes before the one that nobody spoke of, and one that a person ticked is over", () => {
  expect(untrue(work({ boxes })).map(({ box }) => box)).toEqual(["No price in it", "It has a date"]);
  expect(untrue(work({ boxes: boxes.map((one) => ({ ...one, ticked: true })) }))).toEqual([]);
  // After the yes it is decided, and what an agent saw stands beside the boxes.
  expect(wants(work({ boxes, order }, { is: "done", state: "done" }), ME)).toBeUndefined();
  expect(noteOn("No price in it", seenIn(work({ boxes, order }, { is: "done", state: "done" })))?.isBad).toBe(true);
});

/// Scenario: work-pages: Four questions
test("one text of an agent is a question like those of a list", () => {
  expect(asked({ task: line(), questions: [{ text: "Who reads it?", answers: ["Customers", "Shops"] }, { text: "Until when?" }] })).toEqual([{ text: "Who reads it?", choices: ["Customers", "Shops"] }, { text: "Until when?" }]);
  expect(asked({ task: line({ state: { waiting: "Which peas?" }, is: "waits" }) })).toEqual([{ text: "Which peas?" }]);
  expect(asked({ task: line() })).toEqual([]);
});

/// Scenario: create-a-space: Hand over asks the assistant for a plan first
test("a plan first is asked for in the same press, and only if the person wants one", () => {
  expect(give("sys/tasks/letter", 4)).toEqual({ path: "/v1/do/task.give", body: { task: "sys/tasks/letter", saw: 4 } });
  expect(give("sys/tasks/letter", 4, true).body).toEqual({ task: "sys/tasks/letter", saw: 4, plan: true });
});

test("a draft names its work", () => {
  expect(taskOfDraft("sys/drafts/2026-12-30-1f0c/job/1")).toBe("sys/tasks/2026-12-30-1f0c/job");
  expect(taskOfDraft("sys/drafts/2026-12-30-1f0c/count/12")).toBe("sys/tasks/2026-12-30-1f0c/count");
  for (const key of ["fairs/spring", "sys/tasks/2026-12-30-1f0c/job", "sys/drafts/2026-12-30-1f0c"]) expect(taskOfDraft(key), key).toBeUndefined();
});

test("a page of work leads to its task only if there is a plan", () => {
  expect(hasPlan({ is: "plans" })).toBe(false);
  expect(hasPlan({ is: "plan_waits" })).toBe(true);
  expect(hasPlan({ is: "works", approved: { by: "people/ana", version: 1, at } })).toBe(true);
});

test("a plan that waits for a yes is no question", () => {
  const state = { waiting: "its plan waits for a yes" };
  expect(askedIn({ state })).toBeUndefined();
  expect(asked({ task: { state } as TaskLine })).toEqual([]);
});

test("several questions are a number in a list, and one stands there in its words", () => {
  const state = { waiting: "1. Paper or wood? 2. How many?" };
  expect(asksIn({ state, asks: 2 })).toBe("2 questions");
  expect(asksIn({ state: { waiting: "How many?" }, asks: 1 })).toBe("How many?");
  expect(asksIn({ state: "open" })).toBeUndefined();
});

/// Scenario: work-pages: Open without a place
test("a page of work belongs to Tasks until somebody puts it into another page", () => {
  expect(standsAtTasks({ key: "untitled", work: work(writing) })).toBe(true);
  expect(standsAtTasks({ key: "fairs/untitled", work: work(writing) })).toBe(false);
  expect(standsAtTasks({ key: "fairs" })).toBe(false);
  const job = { task: "sys/tasks/letter", title: "Letter", part: "plan", is: "plan_waits" } as unknown as NonNullable<Page["job"]>;
  expect(standsAtTasks({ key: "letter/plan", job })).toBe(true);
  expect(standsAtTasks({ key: "fairs/letter/plan", job })).toBe(false);
});

/// Scenario: work-pages: Open without a place
/// Scenario: work-pages: Put into another page
test("the side marks Tasks for work and its plan, also in another page", () => {
  const job = { task: "sys/tasks/letter", title: "Letter", part: "plan", is: "plan_waits" } as unknown as NonNullable<Page["job"]>;
  expect([isMarkedAtTasks({ work: work(writing) }), isMarkedAtTasks({ job }), isMarkedAtTasks({})]).toEqual([true, true, false]);
});
