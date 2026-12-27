import { expect, test } from "vitest";

import type { Keys } from "../../client/shapes.ts";
import { cameFrom, holdersOf, isGood, rolesFor, standsOf } from "./logins.ts";

type Line = Keys["keys"][number];
const NOW = Date.parse("2026-02-06T09:00:00Z");
const key = (id: string, own: Partial<Line> = {}): Line => ({
  id, name: "people/ana", role: "work", kind: "hand", workspace: "acme", made_at: "2026-02-01T09:00:00Z", ends_at: null, ended_at: null, parent: null, owner: null, computer: null, ...own,
});

test("a key is good until someone ends it or its time is over", () => {
  expect(isGood(key("a"), NOW)).toBe(true);
  expect(isGood(key("a", { ended_at: "2026-02-02T09:00:00Z" }), NOW)).toBe(false);
  expect(isGood(key("a", { ends_at: "2026-02-06T08:59:00Z" }), NOW)).toBe(false);
  expect(isGood(key("a", { ends_at: "2026-02-07T09:00:00Z" }), NOW)).toBe(true);
});

test("whoever ends a key reads all that ends with it", () => {
  const all = [key("a"), key("b", { parent: "a" }), key("c", { parent: "b" }), key("d", { parent: "a", ended_at: "2026-02-02T09:00:00Z" }), key("e")];
  expect(cameFrom("a", all, NOW).map(({ id }) => id)).toEqual(["b", "c"]);
  expect(cameFrom("e", all, NOW)).toEqual([]);
  // What is no tree must still end.
  expect(cameFrom("x", [key("x", { parent: "y" }), key("y", { parent: "x" })], NOW).map(({ id }) => id)).toEqual(["y"]);
});

test("each name has its good keys, and says how many others ended", () => {
  const all = [key("a", { name: "people/ben" }), key("b", { name: "agents/writer" }), key("c", { name: "agents/writer", ended_at: "2026-02-02T09:00:00Z" }), key("d", { name: "agents/old", ended_at: "2026-02-02T09:00:00Z" })];
  expect(holdersOf(all, new Map(), NOW).map(({ name, good, ended }) => [name, good.map(({ id }) => id), ended])).toEqual([
    ["people/ben", ["a"], 0],
    ["agents/old", [], 1],
    ["agents/writer", ["b"], 1],
  ]);
});

test("whoever took the name of an agent reads that keys from before still work", () => {
  const all = [key("a", { name: "agents/writer", owner: "people/ben" }), key("b", { name: "agents/writer", owner: "people/ana" }), key("c", { name: "agents/writer" })];
  expect(holdersOf(all, new Map([["agents/writer", "people/ana"]]), NOW)[0]).toMatchObject({ owner: "people/ana", before: 2 });
  expect(holdersOf(all, new Map([["agents/writer", null]]), NOW)[0]).toMatchObject({ owner: null, before: 0 });
});

test("an agent has the version that holds, and says what waits", () => {
  expect(standsOf({ version: 2, approved: 2, standing: "approved" })).toEqual({ says: "Version 2 is approved.", compare: null });
  expect(standsOf({ version: 3, approved: 1, standing: "waiting" })).toEqual({ says: "Version 1 is approved. Version 3 waits for a person.", compare: 1 });
  expect(standsOf({ version: 3, approved: 1, standing: "refused" })).toEqual({ says: "Version 1 is approved. Version 3 was refused.", compare: 1 });
  expect(standsOf({ version: 1, approved: null, standing: "waiting" })).toEqual({ says: "No version is approved. Version 1 waits for a person.", compare: null });
  expect(standsOf({ version: 1, approved: null, standing: "refused", taken_back: true }).says).toBe("A person took back every approved version, so it gets no task until one is approved. Version 1 was refused.");
  expect(standsOf({})).toEqual({ says: "It has no description of itself.", compare: null });
});

test("an agent is offered no right that the server refuses", () => {
  expect(rolesFor("agents/writer")).toEqual(["work", "read"]);
  expect(rolesFor(" agents/writer")).toEqual(["work", "read"]);
  expect(rolesFor("people/ana")).toEqual(["work", "read", "approve", "manage"]);
});
