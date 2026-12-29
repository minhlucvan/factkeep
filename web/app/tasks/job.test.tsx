import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { TaskLine, TaskPlan, TaskStory } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { isJob, Job, jobSays } from "./job.tsx";

const ME = "people/ana";
const at = "2026-12-30T08:00:00Z";
const GOAL = "We are at the spring fair on 14 March.\nGet *everything* ready, please.";
/** Invented answers, as the app expects them until those of the server are written down. */
const line = (more: Partial<TaskLine> = {}) => ({ key: "sys/tasks/fair", version: 3, title: "Ready for the spring fair", asked_by: ME, for: "agents/events", changed_at: at, is: "to_do", state: "open", ...more }) as TaskLine;
const plan = (more: Partial<TaskPlan> = {}): TaskPlan => ({ page: { key: "spring-fair/plan", version: 2 }, by: "agents/events", at, waits: true, ...more });
const approved = plan({ waits: false, approved: { version: 2, by: ME, at } });
const steps = [line({ key: "sys/tasks/1", title: "Write the page of the fair", is: "done", state: "done" }), line({ key: "sys/tasks/2", title: "Draft the newsletter", for: "agents/penna", state: { claimed: { by: "agents/penna", instance: "w1", until: "2026-12-30T09:00:00Z" } }, is: "in_work" }), line({ key: "sys/tasks/3", title: "Book the stand", for: ME })];
const story = (more: Partial<TaskStory> = {}, own: Partial<TaskLine> = {}) =>
  ({ line: { ...line(own), stage: "ready" }, task: { title: "Ready for the spring fair", goal: GOAL, asked_by: ME, asked_at: at, for: "agents/events", state: "open", tries: 0 }, steps: [], above: [], below: [], beside: [], plan: null, done_when: ["Everybody knows when to be where", "We take little home"], ...more }) as unknown as TaskStory;
const drawn = (one: TaskStory, me: { name: string; role: string } = { name: ME, role: "approve" }) => {
  const space = { me, answers: { read: () => ({}), watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  const going = { place: { path: "/t/fair", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <Job story={one} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
};
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");

test("a server of before says nothing of a plan, and such a task looks as before", () => {
  const { plan: _, done_when: __, ...before } = story();
  expect(isJob(before as TaskStory)).toBe(false);
  expect(isJob(story())).toBe(true);
});

// Scenario: task-plans: The task shows the whole job
test("the page of a task has what is wanted, when it is done, the plan and the tasks, in this order", () => {
  const html = drawn(story({ plan: approved, from_plan: steps }));
  const names = [...html.matchAll(/<h2[^>]*>(.*?)<\/h2>/g)].map(([, name]) => name!.replaceAll(/<[^>]+>/g, ""));
  expect(names).toEqual(["What we want", "Done when", "Pages in this task", "Tasks from the plan"]);
  expect(html, "not one sign of it is another").toContain(GOAL);
  expect(plain(html)).toContain("|Everybody knows when to be where|");
  for (const words of ["Status", "For", "events", "Asked by", "Ana"]) expect(plain(html)).toContain(`|${words}|`);
});

// Scenario: task-plans: An agent plans a job
test("a plan that waits is a page below the task, and the task says for whom it waits", () => {
  const html = drawn(story({ plan: plan() }));
  expect(html).toContain('href="/pages/spring-fair/plan"');
  expect(plain(html)).toContain("events wrote it, and it waits for your yes");
  expect(plain(drawn(story({ plan: plan() }), { name: "people/ben", role: "work" }))).toContain("and it waits for the yes of a person");
  expect(html).not.toContain("Tasks from the plan");
});

// Scenario: task-plans: Ana looks at noon
test("each task of the plan says how far it is and who works on it", () => {
  const html = plain(drawn(story({ plan: approved, from_plan: steps })));
  expect(html).toContain("|1 of 3 done|");
  for (const words of ["Draft the newsletter", "penna", "In work", "Book the stand", "To do"]) expect(html).toContain(`|${words}|`);
  expect(html, "in words, and not only as a picture").toContain("|Draft the newsletter|penna|");
  expect(html).not.toContain("asked by you");
});

test("the status says what happens now, in words", () => {
  const says = (one: TaskStory, decides = true) => jobSays(one, decides).words;
  expect(says(story())).toBe("events begins with it soon");
  expect(says(story({}, { state: { claimed: { by: "agents/events", instance: "w", until: at } }, is: "in_work" }))).toBe("events works on it");
  expect(says(story({ plan: plan() }))).toBe("The plan waits for you");
  expect(says(story({ plan: plan() }), false)).toBe("The plan waits for a yes");
  expect(says(story({ plan: approved, from_plan: steps }))).toBe("The work goes on, 1 of 3 done");
  const asks = { ...steps[1]!, state: { waiting: "How many trays?" }, is: "waits" } as TaskLine;
  expect(says(story({ plan: approved, from_plan: [steps[0]!, asks] })), "what waits for a person comes first").toBe("One task waits for a person");
  expect(says(story({ plan: approved, from_plan: steps }, { state: "done", is: "done" }))).toBe("Done");
  expect(says(story({}, { state: { dropped: "Too late" }, is: "dropped" }))).toBe("Dropped");
  expect(says(story({}, { state: { waiting: "Which fair?" }, is: "waits" }))).toBe("events asks something");
  // Approved once, and somebody changed the plan after that.
  expect(says(story({ plan: plan({ approved: { version: 1, by: ME, at } }), from_plan: steps }))).toBe("A new version of the plan waits for you");
});
