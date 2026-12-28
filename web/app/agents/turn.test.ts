import { expect, test } from "vitest";

import type { PageSteps, RunLine } from "../../client/shapes.ts";
import { followed } from "../starting.tsx";
import { worksFor } from "./turn.ts";

const ME = "agents/builder";
const step = (who: string) => ({ says: "It works.", title: "Works", who });
const steps: PageSteps = {
  page: { key: "handbook/release", version: 2 },
  is_older: false,
  approved: { version: 1, steps: { read_from: [{ page: "F1-A", version: 2 }], lead: "agents/planner", steps: [ME, "agents/checker", ME, "people/ana"].map(step), read_by: "people/ben", read_at: "" } },
};
const run = (name: string, at: string, who?: string, version = 1): RunLine => ({
  run: `sys/runs/${name}`,
  playbook: { key: "sys/steps/f1-a", version },
  scope: "website",
  stage: "going",
  started_by: "people/ben",
  started_at: "",
  work: { page: { key: `releases/${name}`, version: 1 }, title: `Release ${name}`, stage: "running", step: at, doing: "Writes what is new", ...(who && { who }) },
});
const says = (agent: string, ...runs: RunLine[]) => worksFor(agent, runs, () => steps).map(({ name, says, at }) => [name, says, at]);

test("an agent has the work whose step is its own, and says at which it is", () => {
  expect(says(ME, run("14", "step-3", ME), run("15", "step-2", "agents/checker"))).toEqual([["Release 14", "Writes what is new", "step 3 of 4"]]);
});

test("a page is asked for by its id, which has capitals where the address of its steps has none", () => {
  expect(followed(run("14", "step-1"))).toBe("F1-A");
});

test("whoever leads a work has it too, and says who has it now", () => {
  expect(says("agents/planner", run("14", "step-3", ME), run("15", "step-2"))).toEqual([
    ["Release 14", "leads it, now with builder", "step 3 of 4"],
    ["Release 15", "leads it, now with nobody", "step 2 of 4"],
  ]);
});

test("steps of another version say nothing about how many there are, or who leads", () => {
  expect(says(ME, run("14", "step-3", ME, 9))).toEqual([["Release 14", "Writes what is new", "step 3"]]);
  expect(says("agents/planner", run("14", "step-3", ME, 9))).toEqual([]);
  expect(worksFor(ME, [run("14", "step-3", ME)], () => undefined)[0]?.at).toBe("step 3");
  // The work keeps the steps with which it began, and those say it.
  const kept = { ...steps.approved!.steps, lead: "agents/checker", steps: steps.approved!.steps.steps.slice(0, 3) };
  expect(worksFor(ME, [run("14", "step-3", ME, 9)], () => steps, () => kept)[0]?.at).toBe("step 3 of 3");
  expect(worksFor("agents/checker", [run("14", "step-3", ME, 9)], () => steps, () => kept)[0]?.says).toBe("leads it, now with builder");
});
