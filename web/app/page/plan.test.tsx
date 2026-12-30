import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { PlanShown } from "../../client/jobs.ts";
import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { PlanLine, PlanRest, Questions } from "./plan.tsx";

const ME = "people/ana";
const plan = (more: Partial<PlanShown> = {}): PlanShown => ({ page: { key: "people/rules/plan", version: 2 }, by: "agents/admin", at: "2026-12-30T10:12:00Z", seal: "9f2c", steps: [], questions: [], unsure: [], may_start: true, ...more });
const drawn = (what: React.ReactNode, role = "approve") => {
  const space = { me: { name: ME, role }, answers: { read: () => ({}), watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>{what}</GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
};
const nothing = () => undefined;
const line = (more: Partial<Parameters<typeof PlanLine>[0]> = {}) => drawn(<PlanLine is="plan_waits" version={2} plan={plan()} isCurrent hasRead says={[]} notes={[]} news={undefined} isSending={false} onSeen={nothing} onStart={nothing} onLater={nothing} {...more} />);
const button = (html: string, name: string) => new RegExp(`<button([^>]*)>${name}</button>`).exec(html)?.[1];
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");

// Scenario: task-plans: An agent plans a job
test("the line on top of a plan says the version and the two answers, and nothing else", () => {
  expect(plain(line())).toBe("|Version 2|Approve and start|Later|");
  expect(button(line(), "Approve and start")).not.toContain("disabled");
});

// Scenario: task-plans: The plan moved meanwhile
test("what somebody else wrote meanwhile is read before the yes", () => {
  const html = line({ hasRead: false });
  expect(html).toContain("Someone else changed this plan while you had it open.");
  expect(button(html, "Approve and start")).toContain("disabled");
  // The words on the screen are not the ones that the server has, or it did not say yet how it reads them.
  expect(button(line({ isCurrent: false }), "Approve and start")).toContain("disabled");
  expect(button(line({ plan: undefined }), "Approve and start")).toContain("disabled");
});

// Scenario: task-plans: The plan moved meanwhile
test("after a refused yes, what it would do differently stands beside the button", () => {
  expect(plain(line({ says: ["One task begins."], told: ["2 tasks begin."] }))).toContain("|Your yes would now do something else: |One task begins.|");
  expect(plain(line({ says: ["One task begins."], told: ["One task begins."] }))).not.toContain("something else");
});

// Scenario: task-plans: The yes
test("what is unclear is said before the button, and stops nobody", () => {
  const html = line({ notes: ["There is a note at step 2."] });
  expect(html.indexOf("There is a note at step 2.")).toBeGreaterThan(0);
  expect(html.indexOf("There is a note at step 2.")).toBeLessThan(html.indexOf("Approve and start"));
  expect(button(html, "Approve and start")).not.toContain("disabled");
});

// Scenario: task-plans: An agent says yes
test("a plan that cannot start says why beside the button", () => {
  const html = line({ plan: plan({ may_start: false }) });
  expect(button(html, "Approve and start")).toContain("disabled");
  expect(plain(html)).toContain("Only a person who may approve can start it.");
});

// Scenario: task-plans: A person wants it different
test("while the agents change it, nobody is asked for a yes", () => {
  const html = line({ is: "asked" });
  expect(plain(html)).toBe("|Version 2|. Your agents are changing it.|");
  expect(html).not.toContain("<button");
});

// Scenario: task-plans: The plan changes while they work
test("what the yes does stands below the plan, with the new agents in one closed line", () => {
  const step = { name: "a", title: "Print it", says: "", writes: [], after: [], needs: [], will: "begin" } as const;
  const html = drawn(<PlanRest task="t" me={ME} plan={plan({ before: 1, steps: [{ ...step, writes: [], after: [], needs: [] }], agents: [{ key: "agents/archivist", version: 1 }, { key: "agents/checker", version: 1 }] })} told={undefined} />);
  expect(plain(html)).toContain("One task begins.");
  expect(html).toMatch(/<details[^>]*><summary>2 new agents help with this<\/summary>/);
  expect(html).not.toMatch(/<details[^>]* open/);
  expect(button(html, "See what changed since version 1")).toBeDefined();
  // What the server says anew after it refused a yes is marked.
  const marked = drawn(<PlanRest task="t" me={ME} plan={plan({ steps: [{ ...step, writes: [], after: [], needs: [] }] })} told={["2 tasks begin."]} />);
  expect(marked).toContain('<li class="new">One task begins.</li>');
});

// Scenario: task-plans: A question is still open
test("a question has its choices and a line for another answer, and who may not approve can still ask somebody", () => {
  const asks = (more: object = {}) => [{ number: 1, text: "How many trays?", choices: ["40", "60"], holds: [2], ...more }];
  const html = drawn(<Questions task="t" page={{ key: "people/rules/plan", version: 2 }} all={asks()} />);
  expect(plain(html)).toContain("|One question for you|");
  const choice = /<input type="radio"[^>]* value="40"/;
  expect(html).toMatch(choice);
  expect(html).toContain('placeholder="Another answer, or @ to ask somebody"');
  const work = drawn(<Questions task="t" page={{ key: "people/rules/plan", version: 2 }} all={asks()} />, "work");
  expect(work).not.toMatch(choice);
  expect(work).toContain('placeholder="@ asks somebody"');
  const answered = drawn(<Questions task="t" page={{ key: "people/rules/plan", version: 2 }} all={asks({ answer: { question: "", answer: "60", by: "people/ines", at: "" } })} />);
  expect(plain(answered)).toContain("|60|");
  expect(plain(answered)).toContain("Ines");
  expect(answered).not.toMatch(choice);
});
