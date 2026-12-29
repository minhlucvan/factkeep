import { expect, test } from "vitest";

import type { TaskLine, TaskStep, TaskStory } from "../../client/shapes.ts";
import { behind, isWanted, whoHas, until, boxesOf, codeIn, countOf, happened, rowOf, stageOf, textOf, whereTo } from "./says.ts";

const at = "2026-02-06T09:00:00Z";
const ME = "people/ana";
const line: TaskLine = { key: "sys/tasks/a", version: 1, title: "North", asked_by: ME, for: "agents/writer", changed_at: at, is: "to_do", state: "open" };
const claimed = { claimed: { by: "agents/writer", instance: "run-1", until: at } };

test("how far a task is", () => {
  expect(stageOf(line)).toBe("ready");
  expect(stageOf({ ...line, blocked_by: ["sys/tasks/b"] })).toBe("blocked");
  expect(stageOf({ ...line, state: claimed })).toBe("claimed");
  expect(stageOf({ ...line, state: { waiting: "Which?" } })).toBe("waiting");
  expect(stageOf({ ...line, state: { dropped: "Later" } })).toBe("dropped");
  expect(stageOf({ ...line, state: "done" })).toBe("done");
});

test("a row says who works on it, where it may write, and who asked", () => {
  const says = (own: Partial<TaskLine>) => rowOf({ ...line, ...own }, ME).says;
  expect(says({})).toEqual(["for writer", "asked by you"]);
  expect(says({ for: null, asked_by: "people/cy", scope: "prices/energy" })).toEqual(["for anyone", "in Prices / Energy", "asked by Cy"]);
  expect(says({ for: null, state: claimed })).toEqual(["writer works on it", "asked by you"]);
  expect(says({ blocked_by: ["a", "b"] })).toEqual(["for writer", "after 2 tasks", "asked by you"]);
  expect(says({ state: { waiting: "Which money?" } })).toEqual(["for writer", "asked by you"]);
  expect(rowOf({ ...line, state: { waiting: "Which money?" } }, ME).asks).toBe("Which money?");
  expect(rowOf({ ...line, title: "Mend `core`" }, ME).name).toBe("Mend `core`");
  expect(rowOf({ ...line, state: "done", decide: [{ key: "a", version: 1 }] }, ME).label).toEqual({ words: "Needs a yes", tone: "yellow" });
});

test("each step says who did what", () => {
  const step = (version: number, by: string, state: TaskStep["state"], note?: string): TaskStep => ({ version, at, by: by.startsWith("agents/") ? { agent: by, session: "run-1" } : { person: by }, state, ...(note && { note }) });
  const all = [step(1, ME, "open"), step(2, "agents/writer", claimed), step(3, "agents/writer", claimed), step(4, "agents/writer", { waiting: "Which?" }), step(5, "people/cy", "open", "Three are open.\n\nWhich?\n\npeople/cy answered: Euros"), step(6, "agents/writer", claimed, "Three are open.\n\nWhich?\n\npeople/cy answered: Euros"), step(7, "agents/writer", "open", "Too large"), step(8, "agents/writer", "done", "Three lines."), step(9, "people/cy", "open", "Shorter"), step(10, ME, { dropped: "Later" })];
  expect(happened(all, ME).map(({ who, did, words }) => [who, did, words])).toEqual([
    ["You", "started it", ""], ["writer", "took it", ""], ["writer", "goes on with it", ""], ["writer", "asked", "Which?"], ["Cy", "answered", "Euros"], ["writer", "took it", ""],
    ["writer", "gave it back", "Too large"], ["writer", "finished it", "Three lines."], ["Cy", "opened it again", "Shorter"], ["You", "dropped it", "Later"],
  ]);
});

test("a yes to work that is done is no second end of it", () => {
  const all: TaskStep[] = [{ version: 1, at, by: { agent: "agents/writer", session: "run-1" }, state: "done", note: "Three lines." }, { version: 2, at, by: { person: ME }, state: "done", note: "Three lines." }];
  expect(happened(all, ME).map(({ who, did, words }) => [who, did, words])).toEqual([["writer", "finished it", "Three lines."], ["You", "said yes", ""]]);
});

test("a task alone has a box for the work, and one for the yes", () => {
  const story = (own: Partial<TaskStory["line"]>, needs_yes: boolean): TaskStory => ({ line: { ...line, stage: "ready", ...own }, task: { title: "North", goal: "Do it.", asked: 0, asked_at: at, asked_by: ME, depth: 0, state: "open", tries: 0, ...(needs_yes && { needs_yes }) }, steps: [], above: [], below: [], beside: [], beside_more: 0, arrows: [], cut: false });
  const boxes = (own: Partial<TaskStory["line"]>, needs_yes = true) => boxesOf(story(own, needs_yes)).map(({ name, who, state }) => [name, who, state]);
  expect(boxes({}, false)).toEqual([["North", "writer", "now"]]);
  expect(boxes({ state: claimed, stage: "claimed" })).toEqual([["North", "writer", "now"], ["Reads it and says yes", "Ana", "later"]]);
  expect(boxes({ state: "done", stage: "done", decide: [{ key: "a", version: 1 }] })).toEqual([["North", "writer", "done"], ["Reads it and says yes", "Ana", "now"]]);
  expect(boxes({ state: "done", stage: "done" })).toEqual([["North", "writer", "done"], ["Reads it and says yes", "Ana", "done"]]);
  expect(boxes({ state: { dropped: "No" }, stage: "dropped" })).toEqual([["North", "writer", "later"], ["Reads it and says yes", "Ana", "later"]]);
  expect(boxes({ for: null }, false)).toEqual([["North", "Anyone", "now"]]);
});

test("the title does not stand again as the first line, and backticks mark code", () => {
  expect(textOf({ title: "North", goal: "# North\n\nThree lines." })).toBe("Three lines.");
  expect(textOf({ title: "North", goal: "North" })).toBe("");
  expect(textOf({ title: "North", goal: "Northern things." })).toBe("Northern things.");
  expect(codeIn("Run `make it` now")).toEqual(["Run ", { code: "make it" }, " now"]);
  expect(codeIn("One ` alone")).toEqual(["One ` alone"]);
});

test("who does it, short, beside how far it is", () => {
  expect(whoHas(line)).toBe("writer");
  expect(whoHas({ ...line, for: null })).toBe("anyone");
  expect(whoHas({ ...line, for: null, state: claimed })).toBe("writer");
});

test("what needs a yes is narrowed as the list is", () => {
  const one = { ...line, asked_by: "people/cy", scope: "prices/energy" };
  expect(isWanted(one, {})).toBe(true);
  expect(isWanted(one, { for: "agents/writer", asked_by: "people/cy", scope: "prices" })).toBe(true);
  expect(isWanted(one, { scope: "prices/energy" })).toBe(true);
  for (const other of [{ for: "agents/checker" }, { asked_by: ME }, { scope: "price" }, { scope: "prices/energy/gas" }]) expect(isWanted(one, other)).toBe(false);
  expect(isWanted(line, { scope: "prices" })).toBe(false);
});

test("until when somebody works on it", () => {
  const now = new Date(2026, 1, 6, 9).getTime();
  expect(until(new Date(2026, 1, 6, 14, 5).getTime(), now)).toBe("14:05");
  expect(until(new Date(2026, 1, 7, 0, 5).getTime(), now)).toBe("7 Feb 2026, 00:05");
});

test("it says when only the oldest that need a yes stand first", () => {
  expect(behind(undefined)).toBeUndefined();
  expect(behind({ list: [], total: 3, complete: true })).toBeUndefined();
  expect(behind({ list: Array.from({ length: 50 }), total: 1200, complete: false })).toBe("1,200 pages wait for a yes. Tasks of the oldest 50 stand first here, and Today has them all.");
});

test("how many there are", () => {
  expect(countOf(0)).toBe("No tasks");
  expect(countOf(1)).toBe("1 task");
  expect(countOf(10_000)).toBe("10,000 tasks");
});

test("where a draft goes is what its agent wished only if nobody else decides it", () => {
  const draft = { key: "sys/drafts/a/1", place: "handbook/prices" };
  expect(whereTo(draft)).toBe("It goes to Handbook / Prices");
  // The place is only the wish of the agent, so it is not told.
  const ofStep = { ...draft, stays: true };
  expect(whereTo(ofStep)).toBe("The steps or a person decide where it goes");
  expect(whereTo({ ...ofStep, chosen: { place: "news/may", by: ME } })).toBe("It goes to News / May");
  expect(whereTo({ ...ofStep, chosen: { by: ME } })).toBe("It stays with this work");
  // After a stop nothing goes anywhere by itself, whatever was chosen before.
  for (const one of [ofStep, { ...ofStep, chosen: { place: "news/may", by: ME } }]) expect(whereTo(one, true)).toBe("It stays with this work, which was stopped");
});
