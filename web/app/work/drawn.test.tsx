import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Followable, FollowableList, PageStep, PageSteps, Role, RunStory, StepsRead } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { FOLLOWABLE, keptSteps, pageOf, runOf, runsOf, stepsWith, taskOf, triedSteps } from "../questions.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { StandingAt } from "./map.tsx";
import { newOrSame, Way } from "./steps.tsx";
import { HowTheWorkRuns } from "./ways.tsx";

const PAGE = "handbook/release";
const RUN = "sys/runs/x";
const STEPS = "sys/steps/f1-a";
const at = "2026-02-06T09:00:00Z";
const drawn = (part: ReactNode, answers: Record<string, unknown> = {}, role: Role = "approve") => {
  const read = (question: string) => (question in answers ? { answer: { at: 1, value: answers[question] }, state: "fresh" } : {});
  const space = { me: { name: "people/ana", role }, answers: { read, watch: () => () => undefined } } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>{part}</GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
};
const wordsOf = (html: string) => html.replace(/<[^>]*>/g, "").replace(/\s+/g, " ").trim();
const buttons = (html: string) => [...html.matchAll(/<button(?![^>]*class="stp)[^>]*>(.*?)<\/button>/gs)].map(([, inside = ""]) => wordsOf(inside));

const steps: PageStep[] = [
  { says: "The maker puts it together.", title: "Puts it together", role: "Maker", who: "agents/builder" },
  { says: "The owner reads it and signs it.", title: "Reads it and signs it", role: "Owner", who: "people/ana", is_yes: true },
];
const read = { read_from: [], steps, read_by: "people/ben", read_at: at };
const page = { key: PAGE, version: 1 };
const said = (more: Partial<PageSteps>): PageSteps => ({ page, is_older: false, ...more });
const way = (more: Partial<PageSteps>, answers = {}, role?: Role) => drawn(<Way page={PAGE} title="How we release" said={said(more)} onRead={() => undefined} />, answers, role);

test("steps that wait ask for a yes, and say who read them and what was not understood", () => {
  const tried: StepsRead = { commit: 1, page, steps: read, version: 1, is_new: false, unsure: [{ step: 1, why: "two members are called builder" }] };
  const html = way({ waits: { version: 1, steps: read, nobody_signs: "nobody signs here" } }, { [triedSteps(PAGE)]: tried });
  expect(wordsOf(html)).toContain("Ben read these steps from the text. Are they right?");
  expect(wordsOf(html)).toContain("Step 1: Two members are called builder.");
  expect(wordsOf(html)).toContain("Nobody signs here.");
  expect(wordsOf(html)).toContain("Something wrong? Change the text, and read it again.");
  expect(buttons(html)).toEqual(["Yes, work like this", "Read again", "No"]);
});

test("steps of a text that changed since say so, and the first button reads them again", () => {
  const tried: StepsRead = { commit: 1, page, steps: read, is_new: true, unsure: [{ step: 1, why: "another text" }] };
  const html = way({ waits: { version: 1, steps: read } }, { [triedSteps(PAGE)]: tried });
  expect(wordsOf(html)).toContain("The text changed after these steps were read.");
  expect(wordsOf(html)).not.toContain("Are they right?");
  expect(wordsOf(html)).not.toContain("Another text");
  expect(buttons(html)).toEqual(["Read again", "Yes, work like this", "No"]);
  expect(html).toMatch(/class="main"[^>]*>Read again/);
});

test("nobody is asked whether steps are right before it is known that they fit the text", () => {
  const html = way({ waits: { version: 1, steps: read } });
  expect(wordsOf(html)).not.toContain("Are they right?");
  expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Yes, work like this/);
});

test("who may only write says neither yes nor no, and who only reads does nothing", () => {
  const waits = { version: 1, steps: read };
  expect(buttons(way({ waits }, {}, "work"))).toEqual(["Read again"]);
  expect(buttons(way({ waits }, {}, "read"))).toEqual([]);
  expect(buttons(way({ approved: waits, is_older: true }, {}, "read"))).toEqual([]);
});

test("approved steps say how it runs, and how much work is at each", () => {
  const html = way({ approved: { version: 1, steps: { ...read, lead: "agents/planner" } }, at: [2, 1], beside: 1 }, { [runsOf(PAGE)]: { runs: [], complete: true, upto: 1 } });
  expect(wordsOf(html)).toContain("How it runs planner leads");
  expect(wordsOf(html)).toContain("1. Puts it togetherMaker: builder2 here");
  // Scenario: web-pages: A person opens a step
  expect(html, "each step is a row").toMatch(/class="map rows"/);
  expect(html).toMatch(/class="stp yes"[^>]*>.*?tone-yellow">1 here/s);
  expect(wordsOf(html)).toContain("1 more follows older steps");
  expect(buttons(html)).toEqual(["Start"]);
});

test("a text that changed says so, and new steps that wait say it by themselves", () => {
  const approved = { version: 1, steps: read };
  const older = way({ approved, is_older: true });
  expect(wordsOf(older)).toContain("The text changed. New work still follows the steps above.");
  expect(buttons(older)).toEqual(["Start", "Read the steps again"]);
  expect(wordsOf(way({ approved, is_older: true, waits: { version: 2, steps: read } }))).not.toContain("The text changed");
});

test("a page without steps, and a list of work, have no box", () => {
  for (const more of [{}, { is_list: true }]) expect(way(more)).not.toContain("join");
});

const draft = { what: { key: "sys/drafts/x/step-1/1", version: 2 }, title: "Release 14: all of it", is_draft: true, place: "news/fourteen" };
const story = (more: Partial<RunStory> = {}): RunStory => ({
  run: RUN,
  playbook: { key: STEPS, version: 1 },
  scope: "work",
  stage: "going",
  started_by: "people/ana",
  started_at: at,
  works_on: {},
  work: { page: { key: "work/release-14", version: 1 }, title: "Release 14", stage: "waits", step: "step-2", who: "people/ana" },
  steps: [
    { name: "step-1", title: steps[0]!.title, says: steps[0]!.says, task: "sys/tasks/x/step-1", stage: "passed", for: "agents/builder", by: ["agents/builder"], made: [{ ...draft }] },
    { name: "step-2", title: steps[1]!.title, says: steps[1]!.says, task: "sys/tasks/x/step-2", stage: "ready", for: "people/ana" },
  ],
  sign: [{ ...draft }],
  happened: [{ what: "done", at, by: "agents/builder", step: "step-1", gave: [draft.what] }],
  ...more,
});
const draftOf = (run: RunStory) => (run.steps[0]!.made = [{ ...run.steps[0]!.made![0]! }])[0]!;
const work = (run: RunStory, role?: Role, lead?: string, more: Record<string, unknown> = {}) =>
  way({ run: RUN }, { [runOf(RUN)]: run, [keptSteps(STEPS, 1)]: { value: { _steps: { ...read, ...(lead && { lead }) } } }, [stepsWith("F1-A")]: said({}), ...more }, role);

test("whoever signs sees each result with its version and its place before the yes", () => {
  const html = work(story());
  expect(wordsOf(html)).toContain("Your yes is needed. Read what was made:");
  expect(html).toContain('href="/pages/sys/drafts/x/step-1/1?v=2"');
  expect(wordsOf(html)).toContain("builder, draft");
  expect(buttons(html)).toEqual(["Stop", "Goes to News", "Yes, sign it", "Send back"]);
  expect(html.match(/What it made<\/b>/g)).toHaveLength(1);
  expect(wordsOf(html)).toContain("Follows Release");
});

test("what happened calls a result by its title, and only what goes somewhere is a draft", () => {
  const run = story({ happened: [{ what: "done", at, by: "agents/builder", step: "step-1", gave: [draft.what] }] });
  expect(wordsOf(work(run))).toMatch(/What happenedbuilder .*Release 14: all of it/);
  delete draftOf(run).place;
  expect(wordsOf(work({ ...run, sign: run.steps[0]!.made! }))).not.toContain("draft");
});

test("a page that came with sending the work back is linked there by its title, and is no result", () => {
  const key = "sys/drafts/x/step-2/1";
  const back = { what: "sent_back" as const, at, by: "agents/checker", step: "step-2", to: "step-1", why: "Milk is wrong", gave: [{ key, version: 1 }] };
  const run = story({ happened: [back] });
  const html = work(run, "approve", undefined, { [pageOf(key, 1)]: { title: "First check" } });
  expect(wordsOf(html)).toMatch(/What happenedchecker .*Milk is wrong First check/);
  expect(html).toContain('href="/pages/sys/drafts/x/step-2/1?v=1"');
  expect(html.match(/First check/g)).toHaveLength(1);
  expect(wordsOf(work(run))).toMatch(/Milk is wrong a page/);
});

test("the app says nothing in the name of an agent that leads", () => {
  const words = wordsOf(work(story(), "approve", "agents/planner"));
  expect(words).toContain("planner leads");
  expect(words).toContain("Every step before yours is done. Nothing was sent back.");
  const again = story();
  again.happened!.unshift({ what: "sent_back", at, by: "agents/checker", step: "step-2", to: "step-1", why: "Milk is wrong" });
  expect(wordsOf(work(again, "approve", "agents/planner"))).toContain("Every step before yours is done. Sent back and corrected on the way: 1.");
  expect(words).not.toContain("planner says");
});

test("whoever may not say yes gives the step to someone who may", () => {
  const html = work(story(), "work");
  expect(wordsOf(html)).toContain("You may not say yes in this space.");
  expect(buttons(html)).toEqual(["Stop", "Goes to News", "Choose who does it", "Send back"]);
});

test("a reader sees how far it is, and can do nothing", () => {
  const run = story();
  run.work!.who = "people/ben";
  const html = work(run, "read");
  expect(wordsOf(html)).toContain("Waits for Ben.");
  expect(wordsOf(html)).toContain("Goes to News");
  expect(buttons(html)).toEqual([]);
});

test("work of an agent says whether it works on it, and nobody ends what an agent holds", () => {
  const run = (stage: "ready" | "claimed") => {
    const one = story({ sign: [] });
    Object.assign(one.work!, { step: "step-1", who: "agents/builder", stage: "running" });
    Object.assign(one.steps[0]!, { stage, made: [] });
    return work(one);
  };
  expect(wordsOf(run("ready"))).toContain("Waits for builder. It takes this up when it works, wherever it runs.");
  expect(buttons(run("ready"))).toEqual(["Stop", "Done by hand"]);
  expect(wordsOf(run("claimed"))).toContain("builder works on it…");
  expect(buttons(run("claimed"))).toEqual(["Stop"]);
});

const stuck = (why: string, state: unknown, role?: Role) => {
  const one = story({ sign: [] });
  Object.assign(one.work!, { step: "step-1", who: "agents/builder" });
  Object.assign(one.steps[0]!, { stage: "waiting", why, made: [] });
  const task = one.steps[0]!.task;
  return work(one, role, undefined, state === undefined ? {} : { [taskOf(task)]: { line: { key: task, version: 3, state } } });
};

test("the question of an agent stands there as its words, and whoever may answers it there", () => {
  const html = stuck("Which milk?", { waiting: "Which milk?" });
  expect(wordsOf(html)).toContain("builder asks: “Which milk?”");
  expect(buttons(html)).toEqual(["Stop", "Answer", "Choose who does it", "Done by hand"]);
  expect(html.split('class="acts"')).toHaveLength(2);
  expect(buttons(stuck("Which milk?", { waiting: "Which milk?" }, "work"))).toEqual(["Stop", "Choose who does it", "Done by hand"]);
});

test("what the app says about an agent is no quotation, and nobody answers it", () => {
  const html = stuck("builder tried it 3 times, and nothing came", "open");
  expect(wordsOf(html)).toContain("Builder tried it 3 times, and nothing came.");
  expect(wordsOf(html)).not.toContain("“builder");
  expect(buttons(html)).not.toContain("Answer");
  // Until it is known whose words these are, nobody is said to have said them.
  expect(wordsOf(stuck("Which milk?", undefined))).not.toContain("asks");
});

test("work that was stopped says why, and nothing can be done with it", () => {
  const html = work(story({ stage: "stopped", stopped: { by: "people/ben", at, why: "We wait for the tea" }, sign: [] }));
  expect(wordsOf(html)).toContain("Stopped by Ben: We wait for the tea");
  const ended = story({ stage: "stopped", stopped: { by: "people/ben", at, why: "We wait for the tea" }, sign: [] });
  delete ended.work!.step;
  Object.assign(ended.steps[1]!, { stage: "dropped", why: "people/ben stopped the run: We wait for the tea" });
  // Whoever had it stands there still, and it is not done.
  expect(wordsOf(work(ended))).toContain("2. Reads it and signs itOwner: Ana, a yes");
  expect(work(ended).split("stp ok")).toHaveLength(2);
  expect(buttons(html)).toEqual([]);
});

/// Scenario: web-pages: A step comes after the signature
test("after its yes a result that stayed is put somewhere at once, and only by who may say yes", () => {
  const run = story({ sign: [] });
  delete draftOf(run).place;
  run.steps[1]!.stage = "passed";
  run.steps.push({ name: "step-3", title: "Tells everyone", task: "sys/tasks/x/step-3", stage: "ready", for: "people/ben" });
  Object.assign(run.work!, { step: "step-3", who: "people/ben" });
  expect(buttons(work(run))).toEqual(["Stop", "Put it somewhere"]);
  expect(buttons(work(run, "work"))).toEqual(["Stop"]);
  expect(wordsOf(work(run, "work"))).toContain("Stays with this work");
});

test("a result that goes to the top of the space does not go to itself", () => {
  const run = story();
  run.sign = [{ ...draft, place: "fourteen" }];
  expect(buttons(work(run))).toContain("Goes to the top of the space");
  expect(work(run)).toContain("tone-grey");
});

test("nobody is offered a place before it is known whether a yes comes", () => {
  const run = story({ sign: [] });
  run.work!.who = "people/ben";
  const html = way({ run: RUN }, { [runOf(RUN)]: run, [stepsWith("F1-A")]: said({}) });
  expect(wordsOf(html)).toContain("Goes to News");
  expect(buttons(html)).toEqual(["Stop"]);
});

test("after the last step a result that stayed can still go somewhere, with a yes", () => {
  const done = story({ stage: "kept", sign: [] });
  done.work = { ...done.work!, stage: "done" };
  delete done.work.step;
  delete done.steps[0]!.made![0]!.place;
  done.steps[1]!.stage = "passed";
  expect(wordsOf(work(done))).toContain("All steps are done.");
  expect(buttons(work(done))).toEqual(["Put it somewhere"]);
  expect(buttons(work(done, "work"))).toEqual([]);
  done.steps[0]!.made = [{ what: { key: "news/fourteen", version: 1 }, title: "Fourteen", is_draft: false }];
  expect(wordsOf(work(done))).toContain("In News");
});

test("a space says how its work runs only if there is a way of working", () => {
  const list = (pages: Followable[]): FollowableList => ({ pages, complete: true, upto: 1 });
  expect(drawn(<HowTheWorkRuns />, { [FOLLOWABLE]: list([]) })).toBe("");
  const html = drawn(<HowTheWorkRuns />, { [FOLLOWABLE]: list([{ page, title: "How we release", steps: 2, going: 0 }]) });
  expect(wordsOf(html)).toContain("How the work runs");
  expect(html).toContain('aria-label="Start How we release"');
  const both = { [FOLLOWABLE]: list([{ page, title: "How we release", steps: 2, going: 0 }, { page: { key: "handbooks/buy", version: 1 }, title: "How we buy", steps: 2, going: 0 }]) };
  expect(wordsOf(drawn(<HowTheWorkRuns within="handbook" />, both))).not.toContain("How we buy");
  expect(drawn(<HowTheWorkRuns within="shop" />, both)).toBe("");
});

test("a server that says which step is a yes lets a person sign without the words that the work keeps", () => {
  const run = story();
  run.steps[1]!.is_yes = true;
  const asked = (kept: Record<string, unknown>) => way({ run: RUN }, { [runOf(RUN)]: run, ...kept });
  for (const kept of [{}, { [keptSteps(STEPS, 1)]: { value: {} } }]) {
    expect(wordsOf(asked(kept))).toContain("Your yes is needed.");
    expect(buttons(asked(kept))).toEqual(["Stop", "Goes to News", "Yes, sign it", "Send back"]);
  }
  // Another step of the same work is none, and that is known too.
  Object.assign(run.work!, { step: "step-1" });
  Object.assign(run.steps[0]!, { stage: "ready", for: "people/ana" });
  expect(wordsOf(asked({}))).toContain("This step is yours.");
});

// A server of before says it of no step, and one of now leaves it out where it is not so.
test("before it is known whether a step is a yes, nothing can be done with it, and the reason is said", () => {
  const run = story();
  const asked = (kept: Record<string, unknown>) => way({ run: RUN }, { [runOf(RUN)]: run, ...kept });
  const html = asked({});
  expect(wordsOf(html)).not.toContain("This step is yours");
  expect(buttons(html)).toEqual(["Stop"]);
  // The answer is there, and has no steps that can be read.
  const empty = asked({ [keptSteps(STEPS, 1)]: { value: {} } });
  expect(wordsOf(empty)).toContain("The steps of this work cannot be read, so nobody can go on with it here.");
  expect(buttons(empty)).toEqual(["Stop"]);
  delete run.work!.who;
  delete run.steps[1]!.for;
  expect(buttons(asked({}))).toEqual(["Stop"]);
});

test("whoever signs hears what this yes does not cover", () => {
  const mandate = { what: { key: "mandates/prices", version: 1 }, title: "Small moves of prices", is_draft: false, why: "a mandate needs a yes of its own" };
  const run = story();
  run.steps[0]!.made = [draft, mandate];
  const words = wordsOf(work(run));
  expect(words).toContain("Not part of this yes");
  expect(words).toContain("Small moves of prices");
  expect(words).toContain("A mandate needs a yes of its own.");
  expect(words.indexOf("Not part of this yes")).toBeGreaterThan(words.indexOf("Release 14: all of it"));
  expect(wordsOf(work(story()))).not.toContain("Not part of this yes");
});

test("a step that was left out has no tick, and whoever signs hears of it", () => {
  const run = story();
  run.steps[0]!.stage = "skipped";
  const html = work(run);
  expect(html).not.toContain("stp ok");
  expect(wordsOf(html)).toContain("1. Puts it togetherleft out");
  expect(wordsOf(html)).toContain("Step 1 was left out.");
  expect(wordsOf(html)).not.toContain("Every step before yours is done");
  // Nobody sends work back to a step that is left out.
  expect(buttons(html)).not.toContain("Send back");
  const over = story({ stage: "kept", sign: [] });
  over.work = { ...over.work!, stage: "done" };
  delete over.work.step;
  Object.assign(over.steps[0]!, { stage: "dropped" });
  Object.assign(over.steps[1]!, { stage: "passed" });
  expect(wordsOf(work(over))).toContain("Step 1 was left out, and all others are done.");
});

test("below the box stand the properties that the list of work shows", () => {
  const words = wordsOf(work(story()));
  expect(words).toMatch(/StatusWaits for a person ?Started byAna/);
});

test("what happened counts days, names the start in plain letters, and is closed until a step is over", () => {
  const before = (days: number) => new Date(Date.now() - days * 86_400_000).toISOString();
  const began = { what: "started", at: before(14), by: "people/ana" } as const;
  const html = work(story({ happened: [began] }));
  expect(html).toContain("<details>");
  expect(wordsOf(html)).toContain("Ana started it 14 days ago");
  expect(html).not.toMatch(/<b><bdi>Ana<\/bdi><\/b> started/);
  const later = work(story({ happened: [began, { what: "done", at: before(1), by: "agents/builder", step: "step-1" }] }));
  expect(later).toMatch(/<details open="">/);
  expect(wordsOf(later)).toContain("builder finished step 1 yesterday");
  expect(later).toContain("<b><bdi>builder</bdi></b>");
});

test("each state says what it is, and to whom", () => {
  const mine = story({ sign: [] });
  Object.assign(mine.work!, { step: "step-1", who: "people/ana" });
  Object.assign(mine.steps[0]!, { stage: "ready", for: "people/ana", made: [] });
  mine.happened = [{ what: "sent_back", at, by: "agents/checker", step: "step-2", to: "step-1", why: "Milk is wrong" }];
  expect(wordsOf(work(mine))).toContain("This step is yours. Sent back by checker: “Milk is wrong”");
  expect(wordsOf(work(mine, "read"))).toContain("Waits for you, but you can only read here.");
  expect(wordsOf(work(mine, "read"))).not.toContain("This step is yours");
  expect(wordsOf(work(story(), "work"))).toContain("A yes is needed.");
  expect(wordsOf(work(story(), "work"))).not.toContain("Your yes is needed");
  const waits = (decide: { key: string; version: number }[]) => {
    const one = story({ sign: [] });
    Object.assign(one.steps[1]!, { stage: "undecided", decide });
    return wordsOf(work(one));
  };
  expect(waits([{ key: "news/fourteen", version: 1 }])).toContain("Before the next step, someone must say yes to Fourteen.");
  expect(waits([])).toContain("Before the next step, someone must say yes to what was made.");
});

test("work that began with older steps stands at the step with the same sentence", () => {
  const old = { ...read, steps: [{ says: "Another.", title: "Another" }, steps[0]!] };
  const line = { ...story(), playbook: { key: STEPS, version: 1 }, work: { ...story().work!, step: "step-2" } };
  const other = { ...line, run: "sys/runs/y", playbook: { key: "sys/steps/f1-b", version: 2 }, work: { ...line.work, title: "Of another page", step: "step-1" } };
  const answers = { [runsOf(PAGE)]: { runs: [line, other], complete: true, upto: 1 }, [keptSteps(STEPS, 1)]: { value: { _steps: old } } };
  const html = drawn(<StandingAt page={{ ...page, id: "F1-A" }} version={2} steps={steps} place={0} runs={[line, other]} />, answers);
  expect(wordsOf(html)).toBe("Release 14");
  expect(drawn(<StandingAt page={{ ...page, id: "F1-A" }} version={2} steps={steps} place={1} runs={[line, other]} />, answers)).toBe("");
});

test("reading a text that did not change says so", () => {
  const told: string[] = [];
  newOrSame({ is_new: true }, (says) => told.push(says));
  expect(told).toEqual([]);
  newOrSame({ is_new: false }, (says) => told.push(says));
  expect(told).toEqual(["The text says the same as before. Change it, and read it again."]);
});

test("work at one step stands in the order in which it began", () => {
  const one = (run: string, title: string, day: string) => ({ ...story(), run, started_at: `2026-02-${day}T09:00:00Z`, work: { ...story().work!, title, step: "step-1" } });
  const runs = [one("sys/runs/b", "Second", "07"), one("sys/runs/a", "First", "06")];
  expect(wordsOf(drawn(<StandingAt page={{ ...page, id: "F1-A" }} version={1} steps={steps} place={0} runs={runs} />))).toBe("FirstSecond");
});

test("a step that a person did has their name beside its tick, and one to come has nobody yet", () => {
  const run = story({ happened: [{ what: "done", at, by: "people/ben", step: "step-1" }] });
  const steps = run.steps.map(({ for: _, ...line }) => line);
  const html = work({ ...run, steps });
  const rows = [...html.matchAll(/<button[^>]*class="stp[^>]*>(.*?)<\/button>/gs)].map(([, inside = ""]) => wordsOf(inside));
  expect(rows[0]).toContain("Ben");
  expect(rows[0]).not.toContain("nobody yet");
  expect(rows[1]).toContain("nobody yet");
});
