import { expect, test } from "vitest";

import { again, taskFor } from "./asked.ts";

test("one line is a task, and it ends with the yes of a person", () => {
  expect(taskFor("agents/writer", "  Three lines \n for the poster ")).toEqual({ name: "work", title: "Three lines for the poster", goal: "Three lines for the poster", after: [], for: "agents/writer", needs_yes: true });
  expect(taskFor(null, "Count the cups")).not.toHaveProperty("for");
});

test("a task that is asked for again keeps what belonged to it", () => {
  const old = { title: "Count", goal: "Count all cups, also the blue ones.", for: "agents/stock", scope: "stock", inputs: [{ key: "stock/cups", version: 3 }] };
  expect(again(old, "Count once more")).toEqual({ name: "work", title: "Count once more", goal: old.goal, after: [], for: "agents/stock", scope: "stock", inputs: [{ key: "stock/cups" }], needs_yes: true });
});

test("a task without a text of its own follows the new line", () => {
  expect(again({ title: "Count", goal: "Count" }, "Count the plates")).toMatchObject({ title: "Count the plates", goal: "Count the plates" });
});
