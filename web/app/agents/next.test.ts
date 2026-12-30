import { expect, test } from "vitest";

import type { Agents, TaskLine } from "../../client/shapes.ts";
import { asksOf, nextFor, openTab, readsHere, sorted, tabsOf } from "./next.ts";

type Line = Agents["agents"][number];
const line = (more: Partial<Line> = {}): Line => ({ agent: "agents/keeper", approved: 1, seat: { place: "writes", window: true, tools: {} }, stands: "team", heard_at: "2026-12-30T08:00:00Z", quiet: false, ...more });
const task = (key: string, state: TaskLine["state"], changed_at = "2026-12-30T08:00:00Z"): TaskLine => ({ key, version: 1, title: key, state, asked_by: "people/ana", changed_at });

// Scenario: agents-as-pages: The one thing to do next
test("a page offers one thing, by how the agent stands", () => {
  const { heard_at: _, ...never } = line();
  expect(nextFor(never, "manage", false)).toBe("start");
  expect(nextFor(line({ quiet: true }), "manage", false)).toBe("back");
  expect(nextFor(line({ quiet: true, stands: "out" }), "manage", false)).toBe("in");
  expect(nextFor(line(), "manage", false)).toBe("work");
  // Its computer is on or off, and no window is lost.
  expect(nextFor(line({ quiet: true }), "manage", true)).toBe("work");
});

test("nobody is offered what they may not do", () => {
  expect(nextFor(line(), "work", false)).toBe("nothing");
  expect(nextFor(line({ quiet: true }), "work", false)).toBe("back");
  expect(nextFor(line({ quiet: true }), "read", false)).toBe("nothing");
  expect(nextFor(line({ stands: "out" }), "work", false)).toBe("nothing");
  const { approved: _, ...new_ } = line({ waits: 1 });
  expect(nextFor(new_, "manage", false)).toBe("nothing");
  expect(nextFor(line({ seat: { place: "sees", window: true, tools: {} } }), "manage", false)).toBe("nothing");
  // One without a window of its own is started by another agent.
  expect(nextFor(line({ quiet: true, seat: { place: "writes", window: false, tools: {} } }), "manage", false)).toBe("work");
});

// Scenario: agents-as-pages: An agent that a runner starts
// Scenario: agents-as-pages: An agent in a window
// Scenario: agents-as-pages: An agent without a window of its own
test("only one that nobody can write to has no tab for a talk", () => {
  const { approved: _, ...isNew } = line({ waits: 1 });
  const seat = { place: "writes" as const, window: false, tools: {} };
  expect([line(), line({ quiet: true }), isNew, line({ seat }), line({ seat: { ...seat, runs: "plugins/dsh" } })].map(readsHere)).toEqual([true, true, false, false, false]);
  expect(tabsOf(true).map(({ name }) => name)).toEqual(["Overview", "Inbox", "Outbox", "Tasks", "Journal", "Settings"]);
  expect(tabsOf(false).map(({ name }) => name)).toEqual(["Overview", "Tasks", "Journal", "Settings"]);
  expect([openTab("inbox", false), openTab("inbox", true), openTab("tasks", false)]).toEqual(["overview", "inbox", "tasks"]);
});

// Scenario: agents-as-pages: It asks something
test("what it asks stands first, and a plan or something thrown away is no question", () => {
  const all = [task("late", { waiting: "When?" }, "2026-12-30T09:00:00Z"), task("plan", { waiting: "its plan waits for a yes" }), task("early", { waiting: "Who?" }), { ...task("gone", { waiting: "a page" }), thrown_away: true }, task("open", "open")];
  expect(asksOf(all).map(({ asks }) => asks)).toEqual(["Who?", "When?"]);
});

test("what it works on stands before what comes next, and what is over stands apart", () => {
  const claimed = { claimed: { by: "agents/keeper", instance: "one", until: "2026-12-30T10:00:00Z" } };
  const { open, done } = sorted([task("next", "open"), task("over", "done"), { ...task("yes", "done"), decide: [{ key: "sys/drafts/a", version: 1 }] }, task("asks", { waiting: "When?" }), task("now", claimed), task("left", { dropped: "no" })]);
  expect([open.map(({ key }) => key), done.map(({ key }) => key)]).toEqual([["now", "yes", "asks", "next"], ["over", "left"]]);
});
