import { expect, test } from "vitest";

import { COMMANDS, type Command } from "../commands.ts";
import { doable, isMeant } from "./doable.ts";

const HERE = ["yes", "different", "undo", "page", "task", "invite", "settings", "keys", "today", "tasks"];
const now = COMMANDS.filter(({ id }) => HERE.includes(id));
const names = (words: string, all: readonly Command[] = now) => Object.values(doable(words, all)).map((some) => some.map(({ name }) => name));

const HERE = ["yes", "different", "undo", "page", "task", "invite", "agent", "settings", "keys", "today", "tasks"];
const now = COMMANDS.filter(({ id }) => HERE.includes(id));
const names = (words: string, all: readonly Command[] = now) => Object.values(doable(words, all)).map((some) => some.map(({ name }) => name));

/// Scenario: keyboard: Renaming a page without knowing its key
test("the box shows first what works here and then what works anywhere, and only what can be done now", () => {
  expect(names("")).toEqual([
    ["Yes", "No, and say what should be different"],
    ["Show or hide the keys", "Take back the last thing", "New page", "New task", "Invite a person", "New agent", "Settings", "Go to Today", "Go to the tasks"],
  ]);
  expect(names("ren", COMMANDS)[0]).toEqual(["Rename"]);
  expect(names("ren")).toEqual([[], []]);
});

/// Scenario: keyboard: Everyday words
test("everyday words find what does this", () => {
  const first = (words: string) => names(words).flat();
  expect(first("help")).toEqual(["Show or hide the keys"]);
  expect(first("undo")).toEqual(["Take back the last thing"]);
  expect(first("approve")).toEqual(["Yes"]);
  expect(first("refuse")).toEqual(["No, and say what should be different"]);
  expect(first("new")).toEqual(["New page", "New task", "New agent"]);
  expect(first("dark")).toEqual(["Settings"]);
  expect(first("tomato")).toEqual([]);
});

/// Scenario: web-frame: A command that begins with the words comes first
test("a command whose name begins with the words is meant, and one that only fits is not", () => {
  expect(["set", "Settings", "new t"].map((words) => isMeant(words, words === "new t" ? "New task" : "Settings"))).toEqual([true, true, true]);
  expect([isMeant("look", "Settings"), isMeant("s", "Settings"), isMeant("", "Settings")]).toEqual([false, false, false]);
});

test("a lesson is offered only to who asks for one", () => {
  const all = COMMANDS.filter(({ id }) => id === "learn" || id === "today");
  const ids = (words: string) => doable(words, all).anywhere.map(({ id }) => id);
  expect(ids("")).not.toContain("learn");
  expect(ids("help")).toEqual(["learn"]);
  expect(ids("learn")).toEqual(["learn"]);
});
});

/// Scenario: keyboard: Everyday words
test("everyday words find what does this", () => {
  const first = (words: string) => names(words).flat();
  expect(first("help")).toEqual(["Show or hide the keys"]);
  expect(first("undo")).toEqual(["Take back the last thing"]);
  expect(first("approve")).toEqual(["Yes"]);
  expect(first("refuse")).toEqual(["No, and say what should be different"]);
  expect(first("new")).toEqual(["New page", "New task"]);
  expect(first("dark")).toEqual(["Settings"]);
  expect(first("tomato")).toEqual([]);
});

/// Scenario: web-frame: A command that begins with the words comes first
test("a command whose name begins with the words is meant, and one that only fits is not", () => {
  expect(["set", "Settings", "new t"].map((words) => isMeant(words, words === "new t" ? "New task" : "Settings"))).toEqual([true, true, true]);
  expect([isMeant("look", "Settings"), isMeant("s", "Settings"), isMeant("", "Settings")]).toEqual([false, false, false]);
});

test("a lesson is offered only to who asks for one", () => {
  const all = COMMANDS.filter(({ id }) => id === "learn" || id === "today");
  const ids = (words: string) => doable(words, all).anywhere.map(({ id }) => id);
  expect(ids("")).not.toContain("learn");
  expect(ids("help")).toEqual(["learn"]);
  expect(ids("learn")).toEqual(["learn"]);
});
