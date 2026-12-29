import { expect, test } from "vitest";

import { answer, begin, change, isPlanned, planOf, start, type PlanShown, type PlanStep } from "../client/jobs.ts";
import type { Doc } from "../client/shapes.ts";
import { isReadLine, notesOf, planSays, stepsIn, stepsNamed, whyNotStart } from "./plans.ts";

const step = (title: string, more: Partial<PlanStep> = {}): PlanStep => ({ name: title, title, says: "", writes: [], after: [], needs: [], will: "begin", ...more });
const plan = (more: Partial<PlanShown> = {}): PlanShown => ({ page: { key: "people/rules/plan", version: 2 }, by: "agents/admin", at: "2026-12-30T10:12:00Z", seal: "9f2c", steps: [], questions: [], unsure: [], may_start: true, ...more });

// Scenario: task-plans: The yes
test("the yes names the version and the seal that were shown", () => {
  expect(start("sys/tasks/a/job", plan())).toEqual({ path: "/v1/do/plan.start", body: { task: "sys/tasks/a/job", saw: 2, seal: "9f2c" } });
  expect(start("t", plan({ agents: [{ key: "agents/archivist", version: 1 }] })).body).toMatchObject({ agents: [{ key: "agents/archivist", version: 1 }] });
});

// Scenario: task-plans: No agent is named
test("a job is begun with the words as they are, and nobody chooses an agent for the person", () => {
  expect(begin("@penna, write it", "")).toEqual({ path: "/v1/do/job.begin", body: { text: "@penna, write it", plan: true } });
  expect(begin("Write it", "people").body).toEqual({ text: "Write it", plan: true, below: "people" });
});

test("words in a thread name that thread", () => {
  expect(change("t", 2, "Better Leave", { thread: "sys/reviews/a/c1" }).body).toEqual({ task: "t", saw: 2, text: "Better Leave", thread: "sys/reviews/a/c1" });
});

test("a change and an answer say what they are about", () => {
  expect(change("t", 2, "Call it Leave", { at: { passage: { quote: "Holidays" } } }).body).toEqual({ task: "t", saw: 2, text: "Call it Leave", at: { passage: { quote: "Holidays" } } });
  expect(answer("t", "Which year?", "This one").body).toEqual({ task: "t", question: "Which year?", answer: "This one" });
});

test("only the plan of a job is a plan, and it can be changed by words until it is approved", () => {
  const job = { task: "t", title: "A", part: "plan", is: "plan_waits" } as const;
  expect(planOf({ job })).toBe(job);
  expect(planOf({ job: { ...job, part: "task" } })).toBeUndefined();
  expect(planOf({ job: null })).toBeUndefined();
  expect((["asked", "plans", "plan_waits", "works", "done"] as const).map((is) => isPlanned({ is }))).toEqual([true, true, true, false, false]);
});

// Scenario: task-plans: The plan changes while they work
test("what the yes does is said in sentences before it is given", () => {
  const says = planSays(
    plan({
      steps: [step("Write the page", { will: "is_done" }), step("Bring the holidays together", { was: "Write about holidays", will: "change" }), step("Read it", { will: "stay" }), step("Print it"), step("Choose a person", { who: "people/ana" }), step("Pay for it", { who: "people/ines" })],
      questions: [{ number: 1, text: "How many?", holds: [4] }],
      goes: [{ task: "t", title: "Compare it", in_work: "agents/checker" }],
    }),
    "people/ana",
  );
  expect(says).toEqual([
    "3 tasks begin.",
    "You do “Choose a person”.",
    "Ines does “Pay for it”.",
    "“Print it” waits until its question has an answer.",
    "“Bring the holidays together” goes on in other words. It was called “Write about holidays”.",
    "One task goes on as it is.",
    "One task is done and stays.",
    "“Compare it” is taken away. checker works on it now, and that work is lost.",
  ]);
});

// Scenario: task-plans: An agent says yes
test("a plan that cannot start says why", () => {
  expect(whyNotStart(plan())).toBeUndefined();
  expect(whyNotStart(plan({ may_start: false }))).toBe("Only a person who may approve can start it.");
  expect(whyNotStart(plan({ may_start: false, stops: [{ step: 2, why: "It comes after “Paint”, and no step is called that" }] }))).toBe("It cannot start yet. Step 2: It comes after “Paint”, and no step is called that.");
});

test("the lines that the server reads are known, with the steps that they name", () => {
  expect(["Writes: Holidays", "After: 1", "Not by: Read it", "Needs: How many?", "New agent: x"].every(isReadLine)).toBe(true);
  expect(isReadLine("He writes: a page")).toBe(false);
  const titles = ["Write the page", "Write the page again", "Read it"];
  expect(stepsNamed("After: write the page again, Read it", titles)).toEqual([{ from: 7, to: 27, step: 1 }, { from: 29, to: 36, step: 2 }]);
  expect(stepsNamed("After: 1, 3, 9", titles)).toEqual([{ from: 7, to: 8, step: 0 }, { from: 10, to: 11, step: 2 }]);
  expect(stepsNamed("Writes: Read it", titles)).toEqual([]);
});

test("a step is called by its bold words, or by its first sentence", () => {
  const item = (...content: Doc[]): Doc => ({ type: "listItem", content: [{ type: "paragraph", content }] });
  const parts: Doc[] = [{ type: "paragraph" }, { type: "orderedList", content: [item({ type: "text", text: "Write the page.", marks: [{ type: "bold" }] }, { type: "text", text: " From nine files." }), item({ type: "text", text: "Read it. Twice." })] }];
  expect(stepsIn(parts)).toEqual(["Write the page", "Read it"]);
});

const item = (title: string, ...lines: Doc[][]): Doc => ({ type: "listItem", content: [{ type: "paragraph", content: [{ type: "text", text: title }] }, ...(lines.length ? [{ type: "bulletList", content: lines.map((content) => ({ type: "listItem", content: [{ type: "paragraph", content }] })) }] : [])] });
const says = (text: string, href?: string): Doc => ({ type: "text", text, ...(href && { marks: [{ type: "link", attrs: { href } }] }) });

// Scenario: task-plans: The yes
test("what is unclear stands beside its step, and what is about the whole plan above it", () => {
  const parts: Doc[] = [{ type: "orderedList", content: [item("Write it.", [says("Writes: "), says("Fair", "/fair")]), item("Read it.")] }];
  const own = { key: "fair", title: "Ready for the fair" };
  const one = plan({ steps: [step("Write it", { writes: [{ key: "fair", is_new: false }] }), step("Read it", { writes: [{ key: "fair", is_new: false }] })], unsure: [{ step: 2, why: "it does not say where it writes" }, { step: 0, why: "I found nothing that says when the job is done" }] });
  const notes = notesOf(one, parts, own);
  // A place that the plan does not name comes from the server, and nobody approves it unseen.
  expect(notes.beside).toEqual([[], ["Proposed place: “Ready for the fair” and below.", "It does not say where it writes."]]);
  expect(notes.above).toEqual(["I found nothing that says when the job is done.", "There is a note at step 2."]);
  expect(notes.all).toContain("Step 2: It does not say where it writes.");
  // As long as the text and the server do not count the same steps, nothing may stand at a wrong one.
  const other = notesOf(one, [], own);
  expect(other.beside).toEqual([]);
  expect(other.above).toContain("Step 2: It does not say where it writes.");
});

test("a list of questions, and one below “Done when”, has no steps", () => {
  const list = (...all: string[]): Doc => ({ type: "orderedList", content: all.map((one) => item(one)) });
  const heading = (text: string): Doc => ({ type: "heading", content: [{ type: "text", text }] });
  expect(stepsIn([list("Write it."), { type: "paragraph" }, list("Read it."), list("How many?", "Wer?"), heading("Done when"), list("All is there")])).toEqual(["Write it", "Read it"]);
});
