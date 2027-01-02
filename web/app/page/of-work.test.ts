import { expect, test } from "vitest";

import type { RunStory } from "../../client/shapes.ts";
import { placedBy, resultOf } from "./of-work.tsx";

const draft = { what: { key: "sys/drafts/x/step-1/1", version: 1 }, title: "News", is_draft: true, place: "website/news/thirteen" };
const story = (more: Partial<RunStory> = {}): RunStory => ({
  run: "sys/runs/x",
  playbook: { key: "sys/steps/f1", version: 1 },
  scope: "website",
  stage: "going",
  started_by: "people/ana",
  started_at: "",
  works_on: {},
  work: { page: { key: "website/releases/13", version: 1 }, title: "Release 13", stage: "waits", step: "step-2" },
  steps: [
    { name: "step-1", title: "Writes it", task: "sys/tasks/x/step-1", stage: "passed", made: [draft] },
    { name: "step-2", title: "Signs it", task: "sys/tasks/x/step-2", stage: "ready" },
  ],
  happened: [{ what: "done", at: "", by: "agents/writer", step: "step-1", gave: [draft.what] }],
  ...more,
});
const words = [{ says: "", title: "" }, { says: "", title: "", is_yes: true }];

/// Scenario: web-pages: An opened result says to which work it belongs
test("a result says who made it, for which work, and where it goes after the yes", () => {
  expect(resultOf(story(), words, draft.what.key)).toEqual({ by: "agents/writer", work: { key: "website/releases/13", title: "Release 13" }, goes: "website/news" });
  // Of a name that nobody can tell, and of a yes that is over or not known, nothing is said.
  expect(resultOf(story({ happened: [] }), words, draft.what.key)?.by).toBeUndefined();
  const signed = story();
  signed.steps[1]!.stage = "passed";
  expect(resultOf(signed, words, draft.what.key)).toMatchObject({ goes: null });
  expect(resultOf(story(), undefined, draft.what.key)).toMatchObject({ goes: undefined });
  expect(resultOf(story(), words, "sys/drafts/x/step-1/9")).toBeUndefined();
});

/// Scenario: web-pages: A step waits for a yes of its own
test("a result says for which version its step waits, and no longer once the work stopped", () => {
  const waiting = story();
  Object.assign(waiting.steps[0]!, { stage: "undecided", decide: [draft.what] });
  expect(resultOf(waiting, words, draft.what.key)?.asks).toBe(1);
  expect(resultOf(waiting, words, "sys/drafts/x/step-1/9")).toBeUndefined();
  expect(resultOf(story(), words, draft.what.key)).not.toHaveProperty("asks");
  expect(resultOf({ ...waiting, stopped: { by: "people/ana", at: "", why: "" } }, words, draft.what.key)).not.toHaveProperty("asks");
});

/// Scenario: web-pages: A page at its place says which work made it
test("a page at its place names the work only if the work knows it", () => {
  const news = { what: { key: "website/news/thirteen", version: 1 }, title: "News", is_draft: false };
  const run = story({ happened: [{ what: "done", at: "", by: "agents/writer", step: "step-1", gave: [news.what] }] });
  run.steps[0]!.made = [news];
  expect(placedBy(run, news.what.key)).toEqual({ by: "agents/writer", work: { key: "website/releases/13", title: "Release 13" } });
  expect(placedBy(run, "website/news/other"), "whoever writes a page can name any draft").toBeUndefined();
  expect(placedBy(story(), draft.what.key), "a draft is at no place").toBeUndefined();
  expect(placedBy(undefined, news.what.key)).toBeUndefined();
});
