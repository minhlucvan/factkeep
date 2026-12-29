import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { JobShown, JobTask, PlanShown, TaskLine, TaskStory } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { isJob, Job, jobSays } from "./job.tsx";

const ME = "people/ana";
const at = "2026-12-30T08:00:00Z";
const GOAL = "We are at the spring fair on 14 March.\nGet *everything* ready, please.";
/** Invented answers in the shapes of `crates/team/src/shapes/plans.rs`. */
const line = (more: Partial<TaskLine> = {}) => ({ key: "sys/tasks/fair", version: 3, title: "Ready for the spring fair", asked_by: ME, changed_at: at, is: "to_do", state: "open", ...more }) as TaskLine;
const plan = (more: Partial<PlanShown> = {}): PlanShown => ({ page: { key: "spring-fair/plan", version: 2 }, by: "agents/events", at, seal: "9f2c", steps: [], questions: [], unsure: [], may_start: true, ...more });
const approved = plan({ approved: { page: { key: "spring-fair/plan", version: 2 }, by: ME, at, tasks: {} } });
const task = (more: Partial<JobTask>): JobTask => ({ task: "sys/tasks/1", step: "one", title: "One", is: "to_do", gave: [], ...more });
const tasks = [task({ title: "Write the page of the fair", who: "agents/events", is: "done" }), task({ task: "sys/tasks/2", title: "Draft the newsletter", who: "agents/penna", is: "in_work" }), task({ task: "sys/tasks/3", title: "Book the stand", who: ME })];
const job = (more: Partial<JobShown> = {}): JobShown => ({ task: "sys/tasks/fair", version: 3, title: "Ready for the spring fair", want: GOAL, done_when: ["Everybody knows when to be where", "We take little home"], asked_by: ME, is: "asked", tasks: [], ...more });
const drawn = (one: JobShown, me: { name: string; role: string } = { name: ME, role: "approve" }) => {
  const space = { me, answers: { read: () => ({}), watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  const going = { place: { path: "/t/fair", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <Job job={one} line={line()} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
};
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");

test("a task without a plan looks as before", () => {
  const story = (plan?: object) => ({ line: line(), task: { title: "A", goal: "", ...(plan && { plan }) } }) as unknown as TaskStory;
  expect(isJob(story())).toBe(false);
  expect(isJob(story({})), "a plan is wanted, and nobody wrote one yet").toBe(true);
});

// Scenario: task-plans: An agent plans a job
test("the page of a task has what is wanted, when it is done, the plan and the tasks, in this order", () => {
  const html = drawn(job({ is: "works", plan: approved, tasks }));
  const names = [...html.matchAll(/<h2[^>]*>(.*?)<\/h2>/g)].map(([, name]) => name!.replaceAll(/<[^>]+>/g, ""));
  expect(names).toEqual(["What we want", "Done when", "Pages in this task", "Tasks from the plan"]);
  expect(html, "not one sign of it is another").toContain(GOAL);
  expect(plain(html)).toContain("|Everybody knows when to be where|");
  expect(plain(html), "nobody has to choose an agent").toContain("|For|The team|");
  for (const words of ["Status", "Asked by", "Ana"]) expect(plain(html)).toContain(`|${words}|`);
  expect(plain(drawn(job({ for: "agents/penna" })))).toContain("|For|penna|");
});

// Scenario: task-plans: An agent plans a job
test("a plan that waits is a page below the task, and the task says for whom it waits", () => {
  const waits = job({ is: "plan_waits", plan: plan() });
  expect(drawn(waits)).toContain('href="/pages/spring-fair/plan"');
  expect(plain(drawn(waits))).toContain("events wrote it, and it waits for your yes");
  const other = job({ is: "plan_waits", plan: plan({ may_start: false }) });
  expect(plain(drawn(other, { name: "people/ben", role: "work" }))).toContain("and it waits for the yes of a person");
  expect(drawn(waits)).not.toContain("Tasks from the plan");
});

// Scenario: task-plans: Ana looks at noon
test("each task of the plan says how far it is, who works on it and why it waits", () => {
  const waits = task({ task: "sys/tasks/4", title: "Print the prices", is: "waits", why: "It needs an answer: How many trays?" });
  const html = plain(drawn(job({ is: "works", plan: approved, tasks: [...tasks, waits] })));
  expect(html).toContain("|1 of 4 done|");
  expect(html).toContain("|Draft the newsletter|penna|In work|");
  expect(html).toContain("|Book the stand|You|To do|");
  expect(html).toContain("|Print the prices|It needs an answer: How many trays?|");
});

// Scenario: task-plans: A question is still open
test("a question of the plan can be answered where the task waits for it", () => {
  const asks = (more: object = {}) => plan({ questions: [{ number: 1, text: "How many trays?", choices: ["40", "60"], holds: [2], ...more }] });
  const html = drawn(job({ is: "plan_waits", plan: asks() }));
  expect(plain(html)).toContain("How many trays?");
  expect(html).toMatch(/<button[^>]*>40<\/button>/);
  expect(html).toContain('aria-label="Another answer: How many trays?"');
  const answered = drawn(job({ is: "works", plan: asks({ answer: { question: "How many trays?", answer: "60", by: ME, at } }) }));
  expect(plain(answered)).toContain("60");
  expect(answered).not.toMatch(/<button[^>]*>40<\/button>/);
  expect(drawn(job({ is: "plan_waits", plan: asks() }), { name: "people/ben", role: "work" }), "only who may approve answers").not.toMatch(/<button[^>]*>40<\/button>/);
});

test("the status says what happens now, in words", () => {
  const says = (one: JobShown, own: Partial<TaskLine> = {}) => jobSays(one, line(own)).words;
  expect(says(job())).toBe("An agent begins with it soon");
  expect(says(job({ for: "agents/events" }))).toBe("events begins with it soon");
  expect(says(job({ is: "plans", for: "agents/events" }))).toBe("events writes the plan");
  expect(says(job({ is: "plan_waits", plan: plan() }))).toBe("The plan waits for you");
  expect(says(job({ is: "plan_waits", plan: plan({ may_start: false }) }))).toBe("The plan waits for a yes");
  expect(says(job({ is: "works", plan: approved, tasks }))).toBe("The work goes on, 1 of 3 done");
  expect(says(job({ is: "works", plan: approved, tasks: [tasks[0]!, task({ is: "waits" })] })), "what waits for a person comes first").toBe("One task waits for a person");
  expect(says(job({ is: "last_look", plan: approved, tasks }))).toBe("All tasks are over. An agent sums it up");
  expect(says(job({ is: "done" }))).toBe("Done");
  expect(says(job({ is: "dropped" }))).toBe("Dropped");
  expect(says(job({ for: "agents/events" }), { state: { waiting: "Which fair?" }, is: "waits" } as Partial<TaskLine>)).toBe("events asks something");
  expect(says(job({ is: "plan_waits", plan: { ...approved, page: { key: "spring-fair/plan", version: 3 } }, tasks }))).toBe("A new version of the plan waits for you");
});
