import { expect, test } from "vitest";

import { afterGone, stepTo, Trail } from "./step.ts";

/// Scenario: keyboard: Areas
test("one press goes to the next entry or the one before, and at an end it stays", () => {
  expect([stepTo(3, 0, 1), stepTo(3, 1, -1), stepTo(3, 2, 1), stepTo(3, 0, -1), stepTo(3, -1, 1), stepTo(3, -1, -1), stepTo(0, -1, 1)]).toEqual([1, 0, undefined, undefined, 0, 0, undefined]);
});

/// Scenario: keyboard: An entry goes away
test("when an entry leaves the list the next one has the keyboard, or the last one", () => {
  expect([afterGone(3, 1), afterGone(3, 3), afterGone(0, 0)]).toEqual([1, 2, undefined]);
});

/// Scenario: keyboard: From Today to a task and back
test("a step back finds the entry that was opened, also after several steps with the browser", () => {
  const trail = new Trail();
  trail.went("/tasks", "/folder/a");
  trail.went("/folder/a", "");
  expect(trail.cameTo("/folder/a")).toBeUndefined();
  expect(trail.cameTo("/tasks")).toBe("/folder/a");
  expect(trail.isEmpty).toBe(true);
  trail.went("/tasks", "/folder/a");
  trail.went("/folder/a", "/folder/b");
  expect(trail.cameTo("/tasks")).toBe("/folder/a");
  expect(trail.isEmpty).toBe(true);
  // Forward again is no step back.
  trail.went("/today", "/folder/c");
  expect(trail.cameTo("/folder/c")).toBeUndefined();
  expect(trail.isEmpty).toBe(false);
});
