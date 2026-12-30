import { expect, test } from "vitest";

import type { TaskLine } from "../../client/shapes.ts";
import { linesOf } from "./index.tsx";
import { addressFor, askFor, comingIn, saysOf } from "./making.ts";

const task = (more: Partial<TaskLine>): TaskLine => ({ key: "sys/tasks/a1", version: 1, title: "What to order", state: "open", asked_by: "people/ana", scope: "views/order-ab12", changed_at: "2026-12-30T09:00:00Z", ...more });

test("the words of a person are the task, and its place is the address of the view", () => {
  const asked = askFor("What to order this week. With who sells it.", "views/order-ab12", { isNew: true });
  expect(asked).toMatchObject({ title: "What to order this week", scope: "views/order-ab12" });
  expect(asked.goal.startsWith("What to order this week. With who sells it.\n\nMake a view of this at `views/order-ab12`")).toBe(true);
  // The view waits for a yes itself, and nobody was chosen.
  expect(asked).not.toHaveProperty("needs_yes");
  expect(asked).not.toHaveProperty("for");
  expect(askFor("As a chart", "views/low", { who: "agents/buyer" })).toMatchObject({ for: "agents/buyer", scope: "views/low" });
});

test("an address has the first words, and letters that nobody has", () => {
  expect(addressFor("What to order this week. And more.", "ab12")).toBe("views/what-to-order-this-week-ab12");
  expect(addressFor("你好", "ab12")).toBe("views/page-ab12");
});

test("what an agent was asked for stands among the views until it is there, and says how far it is", () => {
  const until = "2026-12-30T10:00:00Z";
  const taken = task({ state: { claimed: { by: "agents/buyer", instance: "one", until } } });
  const there = [{ view: "views/order-ab12", title: "What to order", waits: 1 }];
  expect(comingIn([taken], [])).toEqual([taken]);
  expect(comingIn([taken], there)).toEqual([]);
  expect(comingIn([task({ state: "done" }), task({ state: { dropped: "no" } })], [])).toEqual([]);
  expect([task({}), task({ for: "agents/buyer" }), taken, task({ state: { waiting: "which week?" } })].map(saysOf)).toEqual(["Nobody has begun", "buyer has not begun", "buyer makes it", "Waits for an answer"]);
  expect(linesOf([], {}, [taken]).rows).toEqual([{ page: "views/order-ab12", cells: [{ words: ["What to order"] }, { words: ["buyer makes it"] }] }]);
});
