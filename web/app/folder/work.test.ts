import { expect, test } from "vitest";

import type { RunLine, WorkStage } from "../../client/shapes.ts";
import type { View } from "../../views/view.ts";
import { listOf, othersIn, VIEWS } from "./work.ts";

const run = (name: string, stage: WorkStage, started_by = "people/ben", at = "2026-02-06T09:00:00Z"): RunLine => ({
  run: `sys/runs/${name}`,
  playbook: { key: "sys/steps/f1-a", version: 1 },
  scope: "website",
  stage: stage === "stopped" ? "stopped" : "going",
  started_by,
  started_at: at,
  work: { page: { key: `website/releases/${name}`, version: 1, id: `id-${name}` }, title: `Release ${name}`, stage },
});
// The server gives the newest first, and the list keeps the order in which they were made.
const runs = [run("14", "running", "agents/planner"), run("13", "waits"), run("12", "done"), run("11", "stopped")];
const [all, board] = VIEWS as [View, View];
const titles = (view: View, words = "") => listOf(runs, view, words).groups.map(({ name, rows }) => [name, rows.map(({ title }) => title)]);

test("the list has a line for each work, with how it stands and who started it", () => {
  const { groups, total, all: whole, writes, columns } = listOf(runs, all);
  expect([total, whole, writes, columns.map(({ called }) => called)]).toEqual([4, 4, false, ["Status", "Started by"]]);
  expect(groups[0]?.rows.map(({ key, fields }) => [key, fields["Status"], fields["Started by"]])).toEqual([
    ["website/releases/11", "Stopped", "people/ben"],
    ["website/releases/12", "Done", "people/ben"],
    ["website/releases/13", "Waits for a person", "people/ben"],
    ["website/releases/14", "Running", "agents/planner"],
  ]);
  // A work whose page is in the trash has none.
  const { work: _, ...gone } = run("10", "done");
  expect(listOf([...runs, gone], all).all).toBe(4);
});

/// Scenario: web-pages: The list says how work stands
test("the first line of a work stands in its row, if there is one", () => {
  const told = run("15", "running");
  told.work = { ...told.work!, about: "The spring offer." };
  expect(listOf([told, run("14", "running")], all).groups[0]?.rows.map(({ about }) => about)).toEqual([undefined, "The spring offer."]);
});

test("two works of one day stand in the order in which they were started", () => {
  // The server orders them by their keys, which have the day and then a part by chance.
  const [first, second, third] = [run("c", "running", "people/ana", "2026-02-06T09:00:00Z"), run("a", "running", "people/ana", "2026-02-06T09:00:00.5Z"), run("b", "running", "people/ana", "2026-02-06T11:00:00Z")];
  expect(listOf([first, third, second], all).groups[0]?.rows.map(({ title }) => title)).toEqual(["Release c", "Release a", "Release b"]);
});

/// Scenario: web-pages: A list of work has other pages too
test("a page that is no work is named below the work, also one without text", () => {
  const listed = (key: string, page: { title: string } | null, below = 0) => ({ key, page: page && { ...page, opens: true, version: 1, by: {}, at: "" }, below, written: null });
  const places = [listed("website/releases/14", { title: "Release 14" }), listed("website/releases/house", { title: "The house" }), listed("website/releases/old", null, 3)];
  expect(othersIn(places, runs).map(({ key, title, opens }) => [key, title, opens])).toEqual([["website/releases/house", "The house", true], ["website/releases/old", "Old", true]]);
});

test("the board has a column for each way that work can stand, also an empty one", () => {
  expect(titles(board)).toEqual([["Running", ["Release 14"]], ["Waits for a person", ["Release 13"]], ["Done", ["Release 12"]], ["Stopped", ["Release 11"]]]);
  expect(listOf([], board).groups.map(({ name, count }) => [name, count])).toEqual([["Running", 0], ["Waits for a person", 0], ["Done", 0], ["Stopped", 0]]);
});

test("a filter, an order and a word narrow it as in any other list", () => {
  const only = (test: "is" | "is_not", choice: string): View => ({ ...all, only: { all: [{ property: "status", test, choice }] } });
  expect(titles(only("is", "Done"))).toEqual([[null, ["Release 12"]]]);
  expect(titles(only("is_not", "Done"))).toEqual([[null, ["Release 11", "Release 13", "Release 14"]]]);
  expect(titles({ ...all, only: { any: [{ property: "started_by", test: "is", value: "agents/planner" }, { not: { property: "status", test: "is_not", choice: "Stopped" } }] } })).toEqual([[null, ["Release 11", "Release 14"]]]);
  expect(titles({ ...all, only: { all: [{ property: "status", test: "empty" }] } })).toEqual([]);
  expect(titles({ ...all, sort: [{}] })).toEqual([[null, ["Release 11", "Release 12", "Release 13", "Release 14"]]]);
  expect(titles({ ...all, sort: [{ property: "started_by", down: true }] })[0]?.[1]).toEqual(["Release 11", "Release 12", "Release 13", "Release 14"]);
  expect(titles(all, "release 13")).toEqual([[null, ["Release 13"]]]);
  // By the name that people read.
  expect(titles({ ...all, by: "started_by" })).toEqual([["people/ben", ["Release 11", "Release 12", "Release 13"]], ["agents/planner", ["Release 14"]]]);
});
