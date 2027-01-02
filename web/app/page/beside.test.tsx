import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page, PageSteps, Role, RunStory } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { pageOf, reviewOf, runOf, stepsOf } from "../questions.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { PageBeside } from "./beside.tsx";
import css from "./page.css?raw";

const RUN = "sys/runs/x";
const KEY = "reports/in-the-making/53";
const at = "2026-02-06T09:00:00Z";
const by = { person: "people/ana" };
const page = { key: KEY, version: 1, newest: 1, title: "Week 53", by, at, trashed: false, writes: true, may_approve: true, look: {}, frame: {}, properties: { list: [], beside: [] }, doc: { type: "doc", content: [] }, links: {}, from_file: null, history: [{ version: 1, by, at }], only_words_of_folder: false } as unknown as Page;
const review = { key: KEY, version: 1, latest: 1, evidence: [], sources: {}, sources_total: 0, moved: [], weak: [], cannot_read: [], cannot_read_total: 0, comments_hidden: 0, ignored: 0, decision: null, versions: [], terms: { status: "proposed" }, comments: [] };
const story = (more: Partial<RunStory> = {}) =>
  ({
    run: RUN,
    playbook: { key: "sys/steps/f1-a", version: 1 },
    stage: "kept",
    works_on: {},
    steps: [
      { name: "step-1", title: "Writes the report", task: "sys/tasks/x/1", stage: "passed", for: "agents/reporter", says: "The writer writes the report." },
      { name: "step-2", title: "Reads it and signs it", task: "sys/tasks/x/2", stage: "passed", is_yes: true, says: "The owner signs it." },
    ],
    work: { page: { key: KEY, version: 1 }, title: "Week 53", stage: "done" },
    happened: [
      { what: "started", at, by: "people/ana" },
      { what: "done", at, by: "agents/reporter", step: "step-1" },
      { what: "signed", at, by: "people/ben", step: "step-2" },
    ],
    ...more,
  }) as unknown as RunStory;
const steps: PageSteps = { page: { key: KEY, version: 1 }, is_older: false, run: RUN };
const drawn = (answers: Record<string, unknown>, role: Role = "approve") => {
  const read = (question: string) => (question in answers ? { answer: { at: 1, value: answers[question] }, state: "fresh" } : {});
  const space = { me: { name: "people/ana", role }, answers: { read, watch: () => () => undefined } } as unknown as Space;
  const going = { place: { path: "/pages/reports", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  const html = renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <PageBeside place={KEY} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
  return html.replaceAll(/<[^>]*>/g, " ").replaceAll(/\s+/g, " ").replaceAll(" ,", ",").trim();
};
const known = { [pageOf(KEY)]: page, [reviewOf(KEY, 1)]: review };

/// Scenario: page-runs: A finished work says who signed it
test("a finished work beside its list shows its steps and who signed it, and is no draft", () => {
  const says = drawn({ ...known, [stepsOf(KEY)]: steps, [runOf(RUN)]: story() });
  expect(says).toContain("Writes the report");
  expect(says).toContain("All steps are done.");
  expect(says).toMatch(/Signed by Ben, /);
  expect(says).not.toContain("Draft");
  expect(says).not.toContain("Approve");
});

test("a work that goes on is no draft either, and nobody has signed it yet", () => {
  const run = story({ stage: "going", happened: [{ what: "started", at, by: "people/ana" }] });
  Object.assign(run.steps[1]!, { stage: "ready", for: "people/ben" });
  Object.assign(run.work!, { stage: "waits", step: "step-2", who: "people/ben" });
  const says = drawn({ ...known, [stepsOf(KEY)]: steps, [runOf(RUN)]: run });
  expect(says).toContain("Waits for Ben .");
  expect(says).not.toMatch(/Draft|Signed by|Approve/);
});

test("a page without steps can be approved there, as soon as that is known", () => {
  const plain: PageSteps = { page: { key: KEY, version: 1 }, is_older: false };
  expect(drawn({ ...known, [stepsOf(KEY)]: plain })).toContain("Draft, only you wrote here Approve");
  expect(drawn(known), "it can still be a work").not.toContain("Approve");
});

test("only the title is large there, and not the name of a property", () => {
  const large = [...css.matchAll(/([^\n]*) \{[^}]*font-size: 1\.6875rem/g)].map(([, rule]) => rule);
  expect(large).toEqual(["#beside > .name"]);
});
