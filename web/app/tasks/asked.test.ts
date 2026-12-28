import { expect, test } from "vitest";

import type { Agents, Members } from "../../client/shapes.ts";
import { again, doers, taskFor } from "./asked.ts";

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

test("a task is only offered to an agent that can do it", () => {
  const line = (agent: string, place: string, more: object = {}) => ({ agent, seat: { place, tools: [], window: true }, stands: "team", quiet: true, ...more });
  const agents = { agents: [line("agents/by-hand", "writes"), line("agents/out", "writes", { approved: 1, stands: "out" }), line("agents/refused", "writes"), line("agents/sees", "sees", { approved: 1 }), line("agents/waits", "writes", { waits: 1 }), line("agents/writer", "writes", { approved: 1 })] } as unknown as Agents;
  const members = { members: [{ name: "agents/by-hand", role: "work" }] } as unknown as Members;
  expect(doers(agents, members)).toEqual(["agents/by-hand", "agents/writer"]);
});
