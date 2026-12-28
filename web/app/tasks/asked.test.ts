import { expect, test } from "vitest";

import type { Agents, AtWork } from "../../client/shapes.ts";
import { again, takeTasks, taskFor } from "./asked.ts";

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

test("a task can be given to an agent that may come in, or that was made by hand, and to no other", () => {
  const seat = { place: "writes", window: false, tools: {} } as const;
  const agents: Agents["agents"] = [
    { agent: "agents/approved", approved: 1, seat, stands: "team", quiet: false },
    { agent: "agents/better", approved: 1, waits: 2, seat, stands: "team", quiet: false },
    { agent: "agents/reads", approved: 1, seat: { ...seat, place: "sees" }, stands: "team", quiet: false },
    { agent: "agents/out", approved: 1, seat, stands: "out", quiet: false },
    { agent: "agents/waits", waits: 1, seat, stands: "team", quiet: false },
    // A person said no to its only handbook, or took every yes back.
    { agent: "agents/refused", seat, stands: "team", quiet: false },
    { agent: "agents/by-hand", seat, stands: "team", quiet: false },
  ];
  const pages = agents.map(({ agent: key }) => ({ key, ...(key !== "agents/by-hand" && { version: 1 }) })) as AtWork["agents"];
  expect(takeTasks(agents, pages)).toEqual(["agents/approved", "agents/better", "agents/by-hand"]);
});
