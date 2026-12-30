import { expect, test } from "vitest";

import type { Agents, Today } from "../../client/shapes.ts";
import { isNobodyThere, newlyDone, workOf } from "./handed-over.ts";

const page = { key: "teas/green", version: 4 };
const who = ["people/tom", "agents/stock"];

/// Scenario: keyboard: Work about the page in front
test("the page goes along in the version that was seen, and the result waits for a yes", () => {
  expect(workOf("Compare the prices. All of this year.", { who, chosen: new Map(), pages: [page], isOnlyHere: false })).toEqual({
    name: "work",
    title: "Compare the prices",
    goal: "Compare the prices. All of this year.",
    after: [],
    page: "teas/green",
    inputs: [{ key: "teas/green", version: 4 }],
    needs_yes: true,
  });
  expect(workOf("Compare the prices", { who, chosen: new Map(), pages: [], isOnlyHere: true })).toEqual({ name: "work", title: "Compare the prices", goal: "Compare the prices", after: [], needs_yes: true });
});

/// Scenario: keyboard: Work about selected parts
test("the words of the parts that are selected go along, and never more than the work can hold", () => {
  const with_ = (about: string) => workOf("Make it shorter", { who, chosen: new Map(), pages: [page], isOnlyHere: false, about });
  expect(with_("Sow\n\nIn May")).toMatchObject({ title: "Make it shorter", goal: "Make it shorter\n\nIt is about these words of the page:\n\n> Sow\n> \n> In May" });
  expect(with_("a".repeat(20_000))!.goal.length).toBeLessThan(3_100);
  expect(with_("")).toMatchObject({ goal: "Make it shorter" });
});

/// Scenario: keyboard: Only this page
test("only who wants it narrows the work to the page in front", () => {
  expect(workOf("Shorten it", { who, chosen: new Map(), pages: [page], isOnlyHere: true })).toMatchObject({ scope: "teas/green" });
  expect(workOf("Shorten it", { who, chosen: new Map(), pages: [page], isOnlyHere: false })).not.toHaveProperty("scope");
});

test("several chosen pages go along, and the work stands on none of them", () => {
  const pages = [{ key: "teas/green" }, { key: "teas/black" }];
  const work = workOf("Compare them", { who, chosen: new Map(), pages, isOnlyHere: true });
  expect(work).toMatchObject({ inputs: pages });
  expect(work).not.toHaveProperty("page");
  expect(work).not.toHaveProperty("scope");
});

test("a name behind an at sign says for whom it is, and is no part of the title at its beginning or end", () => {
  const given = (words: string) => workOf(words, { who, chosen: new Map(), pages: [], isOnlyHere: false });
  expect(given("@stock count the cups")).toMatchObject({ for: "agents/stock", title: "count the cups" });
  expect(given("Count the cups @stock")).toMatchObject({ for: "agents/stock", title: "Count the cups" });
  expect(given("Ask @stock for the cups")).toMatchObject({ for: "agents/stock", title: "Ask @stock for the cups" });
  expect(given("Count the cups @tom")).toMatchObject({ for: "people/tom" });
  expect(given("Count the cups @tom")).not.toHaveProperty("needs_yes");
  expect(given("Write to a@b.example")).not.toHaveProperty("for");
  expect(given("@stock")).toBeUndefined();
  expect(given("   ")).toBeUndefined();
});

/// Scenario: keyboard: Nobody is there
test("it is said that nobody is there only if that is known", () => {
  const seat = { place: "writes", window: false, tools: {} } as const;
  const one = (more: Partial<Agents["agents"][number]>): Agents["agents"][number] => ({ agent: "agents/stock", approved: 1, seat, stands: "team", quiet: false, ...more });
  expect(isNobodyThere([one({ quiet: true }), one({ agent: "agents/old", stands: "out" })], [])).toBe(true);
  expect(isNobodyThere([], [])).toBe(true);
  expect(isNobodyThere([one({ quiet: true }), one({ agent: "agents/awake" })], [])).toBe(false);
  expect(isNobodyThere([one({ seat: { ...seat, place: "sees" } })], [])).toBe(true);
  expect(isNobodyThere(undefined, [])).toBe(false);
});

/// Scenario: keyboard: It is done
test("a result is told once, and only of work that was handed over here", () => {
  const today = (...tasks: string[]) => ({ yes: { list: tasks.map((task) => ({ key: `out/${task}`, version: 1, kind: "result", title: `Out of ${task}`, at: "", task })), total: tasks.length, complete: true } }) as unknown as Today;
  const waits = new Set(["a", "b"]);
  expect(newlyDone(today("x"), waits)).toEqual([]);
  expect(newlyDone(today("a", "a", "x"), waits).map(({ task }) => task)).toEqual(["a"]);
  expect(newlyDone(today("a", "b"), new Set(["b"])).map(({ title }) => title)).toEqual(["Out of b"]);
  expect(newlyDone(undefined, waits)).toEqual([]);
});
