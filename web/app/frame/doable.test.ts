import { expect, test } from "vitest";

import { doable, isMeant } from "./doable.ts";

const names = (words: string, role: Parameters<typeof doable>[1] = "manage") => doable(words, role).map(({ name }) => name);

/// Scenario: web-frame: Find does things too
test("the box to find offers what one can do before a word is typed, and what fits the words after it", () => {
  expect(names("")).toEqual(["New page", "New task", "Invite a person", "New agent", "Settings", "Connect a plugin", "Open the graph"]);
  expect(names("set")).toEqual(["Settings"]);
  expect(names("dark")).toEqual(["Settings"]);
  expect(names("new")).toEqual(["New page", "New task", "New agent"]);
  expect(names("tomato")).toEqual([]);
});

test("whoever may not do something is not offered it", () => {
  expect(names("", "read")).toEqual(["Settings", "Open the graph"]);
});

/// Scenario: web-frame: A command that begins with the words comes first
test("a command whose name begins with the words is meant, and one that only fits is not", () => {
  expect(["set", "Settings", "new t"].map((words) => isMeant(words, words === "new t" ? "New task" : "Settings"))).toEqual([true, true, true]);
  expect([isMeant("look", "Settings"), isMeant("s", "Settings"), isMeant("", "Settings")]).toEqual([false, false, false]);
});
