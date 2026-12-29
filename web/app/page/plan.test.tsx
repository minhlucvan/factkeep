import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page, PlanShown, Reviewed } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { Above } from "./above.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }) } as unknown as Going;
/** An invented plan, as the app expects it until the answers of the server are written down. */
const page = (more: object = {}) =>
  ({
    key: "spring-fair/plan", version: 2, newest: 2, trashed: false, title: "Plan: ready for the spring fair", standing: "waiting", waits: true, may_approve: true, values: [], moved: [], history: [], links: {}, properties: { list: [], beside: [] },
    by: { agent: "agents/events" }, at: "2026-12-30T08:00:00Z", plan: { task: { key: "sys/tasks/fair", title: "Ready for the spring fair" } }, ...more,
  }) as unknown as Page;
const review = (more: object = {}) => ({ version: 2, since: null, standing: "waiting", blocks: [], moved: [], weak: [], cannot_read: [], cannot_read_total: 0, ignored: 0, ...more }) as unknown as Reviewed;
type Own = Parameters<typeof Above>[0];
const drawn = (more: Partial<Own> = {}) =>
  renderToStaticMarkup(
    <GoingContext value={going}>
      <Above page={page()} review={review()} me="people/ana" covers={[]} isSeen isCurrent onSeen={() => undefined} decides isReady hasRead news={undefined} onYes={() => undefined} onLater={() => undefined} onRead={() => undefined} onStill={() => undefined} onRefuse={() => undefined} {...more} />
    </GoingContext>,
  );
const button = (html: string, name: string) => new RegExp(`<button([^>]*)>${name}</button>`).exec(html)?.[1];
const plain = (html: string) => html.replaceAll(/<button.*?<\/button>/g, "").replaceAll(/<[^>]+>/g, "").trim();
const yes = { version: 1, by: "people/ana", at: "2026-12-29T10:00:00Z", words: true, fields: [], look: false, own: false, agents_get: 1 };

// Scenario: task-plans: An agent plans a job
test("a plan that waits has one line: who wrote it, its version, and the two answers", () => {
  const html = drawn();
  expect(plain(html)).toMatch(/^events wrote it, version 2/);
  expect(button(html, "Approve and start")).not.toContain("disabled");
  expect(button(html, "Later")).toBeDefined();
  expect(html, "what is wrong with it is said in a comment").not.toContain(">No</button>");
  expect(html).not.toContain("Yes, take it");
});

// Scenario: task-plans: A person types in it
test("a plan that a person changed says whose version it is, and which one was approved", () => {
  const own = page({ version: 3, newest: 3, by: { person: "people/ana" }, approved: { ...yes, version: 2, own: true } });
  expect(plain(drawn({ page: own, review: review({ version: 3, since: 2 }) }))).toMatch(/^Version 2 is approved\. You changed it, version 3/);
  expect(button(drawn({ page: own, review: review({ version: 3, since: 2 }) }), "See what changed")).toBeDefined();
  // The server says "look again" if it was somebody else, and nothing else is different.
  const other = page({ version: 3, newest: 3, by: { person: "people/ben" }, approved: { ...yes, version: 2, look: true } });
  expect(plain(drawn({ page: other, review: review({ version: 3, since: 2 }) }))).toMatch(/^Version 2 is approved\. Ben changed it, version 3/);
});

// Scenario: task-plans: The plan moved meanwhile
test("a plan that changed while it was open is not approved unseen", () => {
  const html = drawn({ hasRead: false, isReady: false });
  expect(html).toContain("Someone else changed this plan while you had it open.");
  expect(button(html, "Approve and start")).toContain("disabled");
});

// Scenario: task-plans: An agent says yes
test("who may not approve sees that it waits, and has no button", () => {
  const html = drawn({ decides: false });
  expect(plain(html)).toMatch(/^events wrote it, version 2, and it waits for the yes of a person/);
  expect(html).not.toContain("<button");
});

test("an approved plan asks for nothing, and a page that is no plan keeps its own answers", () => {
  expect(drawn({ page: page({ waits: false, approved: { ...yes, version: 2 } }) })).toBe("");
  expect(button(drawn({ page: page({ plan: undefined }) }), "Yes, take it")).toBeDefined();
  expect(drawn({ page: page({ plan: undefined }) })).not.toContain("Later");
});

// Scenario: task-plans: The yes
test("what else the yes does stands there before it is given", () => {
  const plan = { agents: [{ key: "agents/checker", version: 1 }], goes: [{ task: "sys/tasks/9", title: "Print the flyers" }], unsure: [{ step: 2, why: "It names no place, so it may write nothing." }] } as unknown as PlanShown;
  const html = plain(drawn({ plan }));
  expect(html).toContain("Your yes also adds checker to the team.");
  expect(html).toContain("It takes away: Print the flyers.");
  expect(html).toContain("Step 2: It names no place, so it may write nothing.");
  expect(plain(drawn({ plan: { unsure: [] } as unknown as PlanShown }))).not.toContain("also adds");
});
