import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { WorkPage } from "../../client/handed.ts";
import type { Page, TaskLine } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { jobOf } from "../../client/jobs.ts";
import { taskOf } from "../questions.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { WorkLine, WorkQuestions, WorkRows } from "./work.tsx";

const ME = "people/ana";
const at = "2026-12-30T08:00:00Z";
const work = (more: Partial<WorkPage> = {}, own: Partial<TaskLine> = {}): WorkPage => {
  const task = { key: "sys/tasks/letter", version: 2, title: "Letter", state: "open", is: "to_do", asked_by: ME, own_page: "letter", changed_at: at, ...own } as TaskLine;
  return { task, is: task.is!, writing: task.writing === true, may_give: false, boxes_to_add: 0, ...more };
};
const writing = { writing: true };
const page = { key: "letter", version: 4, title: "Letter", doc: { type: "doc", content: [{ type: "bulletList", content: [{ type: "listItem", attrs: { done: false }, content: [{ type: "paragraph", content: [{ type: "text", text: "No price in it" }] }] }] }] } } as unknown as Page;
const drawn = (what: React.ReactNode, role = "approve", known: Record<string, unknown> = {}) => {
  const space = { me: { name: ME, role }, answers: { read: (question: string) => (question in known ? { answer: { value: known[question] }, state: "fresh" } : {}), watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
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
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");
const line = (one: WorkPage, more: object = {}) => drawn(<WorkLine page={page} work={one} hasRead news={undefined} isSending={false} onSeen={nothing} onGive={nothing} touched={[]} {...more} />);
const rows = (one: WorkPage, role?: string) => drawn(<WorkRows page={page} work={one} touched={[]} />, role);
const of = (more: object, own: Partial<WorkPage> = {}, task: Partial<TaskLine> = {}, role?: string) => rows(work({ follows: { page: { key: "how/returns", version: 3 }, title: "When something comes back", approved: true, ...more }, ...own }, task), role);
const order = { version: 3, by: ME, at };

// Scenario: work-pages: Handed over
test("while it is written the line is one press, and asks for no name", () => {
  expect(plain(line(work({ may_give: true }, writing)))).toBe("|Hand over|");
  expect(line(work({ order }))).toBe("");
});

test("without a title and a text there is nothing to press", () => {
  const empty = (title: string, text?: string) => ({ ...page, title, doc: { type: "doc", content: [{ type: "paragraph", ...(text && { content: [{ type: "text", text }] }) }] } }) as unknown as Page;
  const pressed = (page: Page) => plain(drawn(<WorkLine page={page} work={work({ may_give: true }, writing)} hasRead news={undefined} isSending={false} onSeen={nothing} onGive={nothing} touched={[]} />));
  expect(pressed(empty("Untitled"))).toBe("");
  expect(pressed(empty("Letter"))).toBe("|Hand over|");
  expect(pressed(empty("Untitled", "Write to them."))).toBe("|Hand over|");
});

test("work whose plan waits leads to the plan", () => {
  const job = { task: "sys/tasks/letter", is: "plan_waits", plan: { page: { key: "letter/plan", version: 1 } }, tasks: [] };
  const html = drawn(<WorkLine page={page} work={work({ order }, { is: "waits", state: { waiting: "its plan waits for a yes" } })} hasRead news={undefined} isSending={false} onSeen={nothing} onGive={nothing} touched={[]} />, "approve", { [jobOf("sys/tasks/letter")]: job });
  expect(html).toContain('href="/pages/letter/plan"');
  expect(plain(html)).toContain("|Its plan| waits for your yes.|");
});

test("who took it stays there while it asks and after it finished, and goes when nobody has it", () => {
  const who = (one: WorkPage) => /Who\|([^|]*)\|/.exec(plain(drawn(<WorkRows page={page} work={one} touched={[]} />, "approve", { [taskOf("sys/tasks/letter")]: { task: { held_by: [{ by: "agents/ruta", instance: "a", at }, { by: "agents/penna", instance: "b", at }] } } })))?.[1];
  expect(who(work({ order }, { is: "waits", state: { waiting: "Which peas?" } }))).toBe("penna");
  expect(who(work({ order }, { is: "done", state: "done" }))).toBe("penna");
  expect(who(work({ order }, { is: "in_work", state: { claimed: { by: "agents/checker", instance: "c", until: at } } }))).toBe("checker");
  expect(who(work({ order }))).toBe("Until");
});

// Scenario: work-pages: The page changed meanwhile
test("what somebody else wrote meanwhile is read before it is handed over", () => {
  const html = line(work({ may_give: true }, writing), { hasRead: false });
  expect(html).toContain("Someone else changed this page while you had it open.");
  expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Hand over/);
});

// Scenario: work-pages: Somebody else writes an order into it
test("if somebody else wrote since, it says who and what, and one press makes it the order", () => {
  const changed = { version: 4, by: "agents/penna", at };
  expect(plain(line(work({ order, changed, may_give: true }, { is: "in_work" })))).toBe("|Changed since you handed it over, by penna.|Hand over again|See what changed|");
  expect(plain(line(work({ order: { ...order, by: "people/tom" }, changed, may_give: true })))).toContain("|Changed since Tom handed it over, by penna.|");
});

// Scenario: work-pages: The page changed meanwhile
test("what somebody else wrote is said once, and compared once", () => {
  const changed = { version: 4, by: "agents/penna", at };
  const news = { version: 4, since: 3, blocks: [{ shape: "paragraph", text: "Bring 200 plants.", marks: [], change: "new" }], also: [{ name: "known by", was: "asserted", now: "derived" }, { name: "status", was: "supported", now: "proposed" }] };
  const words = plain(line(work({ order, changed, may_give: true }, { is: "in_work" }), { hasRead: false, news }));
  expect(words).toContain("|penna changed this page while you had it open. Read what is new before you hand it over.|I read it|");
  expect(words).toContain("Bring 200 plants.");
  for (const other of ["Changed since", "See what changed", "known by", "asserted", "status"]) expect(words, other).not.toContain(other);
});

// Scenario: work-pages: One is not true
test("a result says first which box is not true, and then where to read it", () => {
  const boxes = [{ box: "No price in it", ticked: false, seen: { box: "No price in it", is: false, saw: "It names 4 euros", by: "agents/penna", at } }];
  const html = plain(line(work({ order, boxes }, { is: "waits", state: "done", decide: [{ key: "letters/may", version: 1 }] })));
  expect(html.indexOf("No price in it")).toBeGreaterThan(-1);
  expect(html.indexOf("No price in it")).toBeLessThan(html.indexOf("It waits for your yes"));
  expect(html).toContain("Not true: It names 4 euros");
});

// Scenario: work-pages: Nothing is chosen
test("who, until, state, what it follows and its page are always there, and quiet when empty", () => {
  expect(plain(rows(work({ may_give: true }, writing)))).toBe("|Who|Until|State|Not handed over|Follows|Page|");
});

// Scenario: work-pages: Ana chooses it
// Scenario: work-pages: It has boxes already
test("what it follows leads there, and its other boxes come with one press as long as it is written", () => {
  expect(of({})).toContain('href="/pages/how/returns"');
  expect(plain(of({}))).toContain("|When something comes back|");
  expect(plain(of({}, { boxes_to_add: 2 }, writing))).toContain("|Add its 2 boxes|");
  expect(plain(of({}, { boxes_to_add: 2 }))).not.toContain("Add its");
});

// Scenario: work-pages: No yes yet
test("what is missing at the page that it follows is said beside it", () => {
  expect(plain(of({ approved: false }))).toContain("It has no yes yet");
  expect(plain(of({ page: undefined, missing: "gone" }))).toContain("It is in the trash");
});

// Scenario: work-pages: The handbook changes while an agent works
test("work goes on by the version that it began with, and says which", () => {
  const html = of({ works_by: 2 }, {}, { is: "in_work" });
  expect(html).toContain('href="/pages/how/returns?v=2"');
  expect(plain(html)).toContain("Version 2");
  expect(plain(of({ works_by: 3 }))).not.toContain("Version");
});

// Scenario: work-pages: Begin without the answers
test("an agent that asks before it begins can go on without, and one that asks in the middle of it cannot", () => {
  const asks = (one: WorkPage) => plain(drawn(<WorkQuestions page={page} work={one} touched={[]} />));
  expect(asks(work({ questions: [{ text: "Who reads it?", answers: ["Shops"] }] }))).toContain("|Begin without answers|");
  const middle = asks(work({}, { is: "waits", state: { waiting: "Which peas?" } }));
  expect(middle).toContain("|Which peas?|");
  expect(middle).not.toContain("Begin without");
  expect(plain(rows(work({}, { is: "waits", state: { waiting: "Which peas?" } })))).toContain("|State|Waits for an answer|");
  expect(asks(work())).toBe("");
});

test("a reader changes nothing", () => {
  const html = of({}, { boxes_to_add: 1 }, writing, "read");
  expect(html).not.toContain("<button");
  expect(html).toContain('href="/pages/how/returns"');
});
