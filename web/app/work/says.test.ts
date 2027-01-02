import { expect, test } from "vitest";

import type { Result, RunLine, RunStep, RunStory } from "../../client/shapes.ts";
import { beforeIt, hasYesAhead, isLeftOut, madeBy, placeNow, saidBack, signed, signedBy, standAt, toSign, trailOf, turnOf } from "./says.ts";
import { whoCan } from "./who.ts";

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

/// Scenario: page-runs: A finished work says who signed it
test("only a work that is over was signed, and not one that was sent back or stopped", () => {
  const at = "2026-02-06T10:00:00Z";
  const over = [step(1, { stage: "passed" }), step(2, { stage: "passed" })];
  const sign = { what: "signed", at, by: "people/ana" } as const;
  const back = { what: "sent_back", at, by: "people/ben" } as const;
  expect(signedBy(run(9, over, { happened: [back, sign] }))).toEqual({ by: "people/ana", at });
  expect(signedBy(run(9, over, { happened: [sign, back] }))).toBeUndefined();
  expect(signedBy(run(9, over)), "no step of it was a yes").toBeUndefined();
  expect(signedBy(run(1, [over[0]!, step(2)], { happened: [sign] })), "a step comes after the yes").toBeUndefined();
  expect(signedBy(run(9, over, { happened: [sign], stopped: { by: "people/ana", at, why: "No tea" } }))).toBeUndefined();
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
/// Scenario: web-pages: Two worked on one step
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
  expect(hasYesAhead([step(1, { made: [made] }), step(2, { is_yes: true })], undefined, made.what.key)).toBe(true);
});

test("whoever made a result is named also after it went to its place", () => {
  const [first, news] = [result("sys/drafts/x/step-1/1", 1), result("sys/drafts/x/step-1/2", 3)];
  const there = result("news/14", 1, { is_draft: false });
  // Its step names the page now, in the place where the draft was. What happened keeps the draft.
  const made = (...gave: Result[]) => madeBy(run(9, [step(1, { stage: "passed", made: [there, first], gave: gave.map(({ what }) => what) })], { happened: [done(1, "agents/builder", first), done(1, "agents/writer", first, news)] }));
  expect(made(first, there).map(({ what, by }) => [what.key, by])).toEqual([["news/14", "agents/writer"], [first.what.key, "agents/writer"]]);
  // If something came since, nobody can say which is which.
  expect(made(first, news, there)[0]?.by).toBeUndefined();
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
  const old = [{ says: "Gone", title: "Tries it" }, { says: "Signs it", title: "Another" }, { says: "Tries it", title: "Another" }];
  const line = (name: string, stage: RunLine["stage"] = "going"): RunLine => ({ ...run(0, []), stage, work: { page, title: "R", stage: "running", step: name } });
  // The whole sentence counts, and not its few words, as the server counts it.
  expect(["step-1", "step-2", "step-3"].map((name) => standAt(line(name), old, steps))).toEqual([undefined, 1, 0]);
  expect(standAt(line("step-2"), steps, steps)).toBe(1);
  expect(standAt(line("step-1", "kept"), steps, steps)).toBeUndefined();
  // Two steps with the same sentence: the one at the same place.
  expect(standAt(line("step-2"), [steps[0]!, steps[0]!], [steps[0]!, steps[0]!])).toBe(1);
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

test("a signature is told without what was signed, which stands above", () => {
  const told = trailOf(run(2, [step(1), step(2)], { happened: [{ what: "signed", at: "", by: "people/ana", step: "step-2", gave: [page] }] }));
  expect(told).toEqual([{ by: "people/ana", did: "signed it", isStart: false, at: "", gave: [] }]);
});

test("a step that ended with the work was not left out", () => {
  const stopped = { by: "people/ben", at: "", why: "We wait for the tea" };
  const ended = step(2, { stage: "dropped", why: "people/ben stopped the run: We wait for the tea" });
  const own = step(1, { stage: "dropped", why: "Nobody asked for it" });
  expect([own, ended].map((one) => isLeftOut(one, { stopped }))).toEqual([true, false]);
  expect([own, ended].map((one) => isLeftOut(one, {}))).toEqual([true, true]);
});

test("a step is given to people first, and only to who can take it", () => {
  const seat = (place: "sees" | "writes") => ({ place, window: true, tools: {} });
  const agent = (name: string, more: object = {}) => ({ name, role: "work" as const, line: { agent: name, approved: 1, seat: seat("writes"), stands: "team" as const, quiet: false, ...more } });
  const all = [
    { name: "people/ana", role: "manage" as const }, { name: "people/ben", role: "work" as const }, { name: "people/di", role: "read" as const },
    agent("agents/admin", { seat: seat("sees") }), agent("agents/answerer", { approved: undefined, waits: 1 }), agent("agents/gone", { stands: "out" }),
    agent("agents/new", { stands: { trial: { results: 5 } } }), { name: "agents/plain", role: "work" as const }, { name: "agents/releaser" }, agent("agents/writer"),
  ];
  expect(whoCan(all as never, false)).toEqual(["people/ana", "people/ben", "agents/plain", "agents/writer"]);
  expect(whoCan(all as never, true)).toEqual(["people/ana"]);
});

test("a step that was left out is not done, and what was sent back is counted whoever did it", () => {
  const skipped = run(2, [step(1, { stage: "passed" }), step(2, { stage: "skipped" }), step(3)]);
  expect(beforeIt(skipped)).toEqual({ left: [2], back: 0 });
  const back = [{ what: "sent_back", at: "", by: "agents/checker", to: "step-1" }, { what: "refused", at: "", by: "people/ana", step: "step-1" }] as const;
  expect(beforeIt({ ...skipped, happened: [...back] }).back).toBe(2);
});

test("whoever does a step again hears why, until it is done", () => {
  const sent = { what: "sent_back", at: "", by: "agents/checker", step: "step-2", to: "step-1", why: "Milk is wrong" } as const;
  const one = run(0, [step(1), step(2)], { happened: [sent] });
  expect(saidBack(one, "step-1")).toEqual({ by: "agents/checker", why: "Milk is wrong" });
  expect(saidBack(one, "step-2")).toBeUndefined();
  expect(saidBack({ ...one, happened: [sent, { what: "done", at: "", by: "people/ana", step: "step-1" }] }, "step-1")).toBeUndefined();
  expect(saidBack({ ...one, happened: [{ what: "refused", at: "", by: "people/ben", step: "step-1", why: "Too long" }] }, "step-1")).toEqual({ by: "people/ben", why: "Too long" });
});

test("why a work was stopped stands in its box, and not a second time", () => {
  expect(trailOf(run(0, [step(1)], { happened: [{ what: "stopped", at: "", by: "people/ben", why: "We wait" }] }))).toEqual([]);
});
