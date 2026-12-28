import { expect, test } from "vitest";

import type { Result, RunLine, RunStep, RunStory } from "../../client/shapes.ts";
import { hasYesAhead, madeBy, placeNow, signed, standAt, toSign, trailOf, turnOf } from "./says.ts";

const step = (at: number, more: Partial<RunStep> = {}): RunStep => ({ name: `step-${at}`, title: `Step ${at}`, task: `sys/tasks/x/step-${at}`, stage: "blocked", ...more });
const result = (key: string, version: number, more: Partial<Result> = {}): Result => ({ what: { key, version }, title: key, is_draft: true, ...more });
const page = { key: "work/release-14", version: 1 };
const run = (at: number, steps: RunStep[], more: Partial<RunStory> = {}): RunStory => ({
  run: "sys/runs/x",
  playbook: { key: "sys/steps/f1", version: 1 },
  scope: "work",
  stage: "going",
  started_by: "people/ana",
  started_at: "2026-02-06T09:00:00Z",
  works_on: {},
  steps,
  work: { page, title: "Release 14", stage: "running", ...(steps[at] && { step: steps[at].name, ...(steps[at].for && { who: steps[at].for }) }) },
  ...more,
});

test("a work is at the step that the server names, also after it was sent back", () => {
  expect(placeNow(run(0, [step(1), step(2, { stage: "passed" })]))).toBe(0);
  expect(placeNow(run(9, [step(1, { stage: "passed" }), step(2, { stage: "skipped" })]))).toBe(2);
  expect(placeNow(run(9, [step(1, { stage: "passed" }), step(2)]))).toBe(1);
});

test("it says whose turn it is", () => {
  const turn = (more: Partial<RunStep>, isYes = false, me = "people/ana") => turnOf(run(0, [step(1, more)]), me, isYes);
  expect(turn({ for: "people/ana" }, true)).toEqual({ is: "mine", isYes: true });
  expect(turn({ for: "people/ana" }, true, "people/ben")).toEqual({ is: "other", who: "people/ana" });
  expect(turn({ for: "agents/builder", stage: "ready" })).toEqual({ is: "agent", who: "agents/builder", isAtWork: false });
  expect(turn({ for: "agents/builder", stage: "claimed" })).toEqual({ is: "agent", who: "agents/builder", isAtWork: true });
  expect(turn({ stage: "waiting" })).toEqual({ is: "nobody", isYes: false });
  expect(turn({ for: "agents/builder", stage: "waiting", why: "Which milk?" })).toMatchObject({ is: "stuck", why: "Which milk?" });
  expect(turn({ for: "agents/builder", stage: "undecided", decide: [page] })).toEqual({ is: "undecided", pages: [page] });
});

test("an agent that left has no turn, and it is said who it was", () => {
  const left = run(0, [step(1, { for: "agents/builder", stage: "waiting" })]);
  delete left.work!.who;
  expect(turnOf(left, "people/ana", false)).toEqual({ is: "nobody", left: "agents/builder", isYes: false });
});

test("a work that is stopped or done waits for nobody", () => {
  const stopped = { by: "people/ben", at: "", why: "We wait for the tea" };
  expect(turnOf(run(0, [step(1, { for: "people/ana" })], { stopped }), "people/ana", true)).toMatchObject({ is: "stopped", by: "people/ben" });
  expect(turnOf(run(9, [step(1, { stage: "passed" })]), "people/ana", false)).toEqual({ is: "over" });
});

const done = (at: number, by: string, ...gave: Result[]) => ({ what: "done" as const, at: "", by, step: `step-${at}`, gave: gave.map(({ what }) => what) });
// Scenario: web-pages: Two worked on one step
test("a result has the name of whoever ended its step last, and no name if nobody can tell", () => {
  const [text, part] = [result("sys/drafts/x/step-1/1", 2), result("sys/drafts/x/step-1.photo/1", 1)];
  // The server sorts who worked on a step by their names.
  const steps = [step(1, { made: [text, part], by: ["agents/builder", "people/zoe"] })];
  const names = (happened: RunStory["happened"]) => madeBy(run(9, steps, { ...(happened && { happened }) })).map(({ by }) => by);
  expect(names([done(1, "people/zoe", text), done(1, "agents/builder", text)])).toEqual(["agents/builder", undefined]);
  expect(names(undefined)).toEqual([undefined, undefined]);
});

test("a place is a choice only while the yes about this result is still to come", () => {
  const made = result("sys/drafts/x/step-1/1", 1);
  const words = [false, true, false, true].map((is_yes) => ({ says: "", title: "", is_yes }));
  const ahead = (...stages: RunStep["stage"][]) => hasYesAhead(stages.map((stage, at) => step(at + 1, { stage, ...(at === 0 && { made: [made] }) })), words, made.what.key);
  expect(ahead("passed", "ready", "blocked", "blocked")).toBe(true);
  // The later yes is about what comes after the first one.
  expect(ahead("passed", "passed", "ready", "blocked")).toBe(false);
  expect(ahead("passed", "undecided", "blocked", "blocked")).toBe(false);
  expect(ahead("passed", "skipped", "ready", "blocked")).toBe(true);
  expect(ahead("passed", "dropped", "passed", "passed")).toBe(false);
  // What is left out itself is signed by nobody.
  expect(ahead("skipped", "ready", "blocked", "blocked")).toBe(false);
  expect(hasYesAhead([step(1, { made: [made] }), step(2)], undefined, made.what.key)).toBeUndefined();
});

test("a signature names each result that was shown, its version and its place, and nothing else", () => {
  const news = result("sys/drafts/x/step-3/1", 2, { place: "news/14" });
  const older = result("sys/drafts/x/step-1/1", 1);
  const work = run(1, [step(1, { made: [older] }), step(3, { made: [result(news.what.key, 2)] })], { sign: [news], happened: [done(1, "agents/builder", older), done(3, "agents/writer", news)] });
  expect(madeBy(work).map(({ what, by, place }) => [what.key, by, place])).toEqual([["sys/drafts/x/step-1/1", "agents/builder", undefined], ["sys/drafts/x/step-3/1", "agents/writer", "news/14"]]);
  const shown = toSign(work);
  expect(shown).toEqual([{ ...news, by: "agents/writer" }]);
  expect(signed("sys/runs/x", "step-4", [...shown, older])).toEqual({ run: "sys/runs/x", step: "step-4", results: [{ key: news.what.key, saw: 2, place: "news/14" }, { key: older.what.key, saw: 1 }] });
});

test("older work stands at the step with the same words", () => {
  const steps = ["Tries it", "Signs it"].map((title) => ({ title, says: title }));
  const line = (version: number, name: string, doing: string, stage: RunLine["stage"] = "going"): RunLine => ({ ...run(0, []), stage, playbook: { key: "s", version }, work: { page, title: doing, stage: "running", step: name, doing } });
  const all = [line(2, "step-1", "Tries it"), line(1, "step-3", "Tries it"), line(1, "step-1", "Gone"), line(2, "step-1", "Tries it", "kept")];
  expect(standAt(all, 2, steps, 0)).toEqual(all.slice(0, 2));
  expect(standAt(all, 2, steps, 1)).toEqual([]);
});

test("what happened is told in order, and a note is no reason", () => {
  const at = "2026-02-06T09:00:00Z";
  const told = trailOf(run(0, [step(1), step(2)], {
    happened: [
      { what: "started", at, by: "people/ana" },
      { what: "taken", at, by: "agents/builder", step: "step-1" },
      { what: "done", at, by: "agents/builder", step: "step-1", why: "all of it", gave: [page] },
      { what: "sent_back", at, by: "agents/checker", step: "step-2", to: "step-1", why: "Milk is wrong" },
      { what: "given", at, by: "people/ana", step: "step-1", to: "people/ben" },
    ],
  }));
  expect(told.map(({ by, did, why }) => [by, did, why])).toEqual([
    ["people/ana", "started it", undefined],
    ["agents/builder", "finished step 1", undefined],
    ["agents/checker", "sent it back to step 1", "Milk is wrong"],
    ["people/ana", "gave step 1 to Ben", undefined],
  ]);
  expect(told[1]?.gave).toEqual([page]);
});
