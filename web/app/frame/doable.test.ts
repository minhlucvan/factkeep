import { expect, test } from "vitest";

import { doable } from "./doable.ts";

const names = (words: string, role: Parameters<typeof doable>[1] = "manage") => doable(words, role).map(({ name }) => name);

/// Scenario: web-frame: Find does things too
test("the box to find offers what one can do before a word is typed, and what fits the words after it", () => {
  expect(names("")).toEqual(["New page", "New task", "Invite somebody", "Settings", "Connect a plugin", "Open the graph"]);
  expect(names("set")).toEqual(["Settings"]);
  expect(names("dark")).toEqual(["Settings"]);
  expect(names("new")).toEqual(["New page", "New task"]);
  expect(names("tomato")).toEqual([]);
});

test("whoever may not do something is not offered it", () => {
  expect(names("", "read")).toEqual(["Settings", "Open the graph"]);
});
