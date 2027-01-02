import { expect, test } from "vitest";

import type { Agents, TaskLine } from "../../client/shapes.ts";
import { asksOf, hasTalkOf, openTab, readsHere, sorted, tabsOf } from "./next.ts";

type Line = Agents["agents"][number];
const line = (more: Partial<Line> = {}): Line => ({ agent: "agents/keeper", approved: 1, seat: { place: "writes", window: true, tools: {} }, stands: "team", heard_at: "2026-12-30T08:00:00Z", quiet: false, ...more });
const task = (key: string, state: TaskLine["state"], changed_at = "2026-12-30T08:00:00Z"): TaskLine => ({ key, version: 1, title: key, state, asked_by: "people/ana", changed_at });

/// Scenario: agents-as-pages: An agent that a runner starts
/// Scenario: agents-as-pages: An agent in a window
/// Scenario: agents-as-pages: An agent without a window of its own
test("the same six tabs are for every agent that people may write to; one that nobody writes to has no Inbox or Outbox", () => {
  const { approved: _, ...isNew } = line({ waits: 1 });
  const seat = { place: "writes" as const, window: false, tools: {} };
  const helper = line({ seat });
  const runner = line({ seat: { ...seat, runs: "plugins/dsh" } });
  const adminNew = line({ agent: "agents/admin", waits: 1, seat: { place: "writes", window: true, tools: {} } });
  const { approved: _a, ...adminBefore } = adminNew;
  expect([line(), line({ quiet: true }), isNew, helper, runner, adminBefore].map(readsHere)).toEqual([true, true, false, false, false, false]);
  expect([line(), line({ quiet: true }), isNew, helper, runner, adminBefore].map(hasTalkOf)).toEqual([true, true, true, false, true, true]);
  expect(tabsOf(true).map(({ name }) => name)).toEqual(["Overview", "Inbox", "Outbox", "Tasks", "Journal", "Settings"]);
  expect(tabsOf(false).map(({ name }) => name)).toEqual(["Overview", "Tasks", "Journal", "Settings"]);
  expect([openTab("inbox", false), openTab("inbox", true), openTab("tasks", false)]).toEqual(["overview", "inbox", "tasks"]);
});

/// Scenario: agents-as-pages: It asks something
test("what it asks stands first, and a plan or something thrown away is no question", () => {
  const all = [task("late", { waiting: "When?" }, "2026-12-30T09:00:00Z"), task("plan", { waiting: "its plan waits for a yes" }), task("early", { waiting: "Who?" }), { ...task("gone", { waiting: "a page" }), thrown_away: true }, task("open", "open")];
  expect(asksOf(all).map(({ asks }) => asks)).toEqual(["Who?", "When?"]);
});

test("what it works on stands before what comes next, and what is over stands apart", () => {
  const claimed = { claimed: { by: "agents/keeper", instance: "one", until: "2026-12-30T10:00:00Z" } };
  const { open, done } = sorted([task("next", "open"), task("over", "done"), { ...task("yes", "done"), decide: [{ key: "sys/drafts/a", version: 1 }] }, task("asks", { waiting: "When?" }), task("now", claimed), task("left", { dropped: "no" })]);
  expect([open.map(({ key }) => key), done.map(({ key }) => key)]).toEqual([["now", "yes", "asks", "next"], ["over", "left"]]);
});
