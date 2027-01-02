import { useState } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { WorkPage } from "../../client/handed.ts";
import type { PlanShown } from "../../client/jobs.ts";
import type { Page, Reviewed, TaskLine } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { pageOf, reviewOf, taskOf } from "../questions.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { useJudged } from "./judged.tsx";

const ME = "people/ana";
const at = "2026-12-30T08:00:00Z";
const page = (more: object = {}) =>
  ({ key: "letter", version: 4, newest: 4, trashed: false, title: "Letter", may_approve: true, writes: true, values: [], moved: [], history: [], links: {}, properties: { list: [], beside: [] }, by: { agent: "agents/penna" }, at, ...more }) as unknown as Page;
const review = { version: 4, standing: "nothing", blocks: [], moved: [], weak: [], cannot_read: [], cannot_read_total: 0, ignored: 0, evidence: [], sources: {}, sources_total: 0, terms: { status: "proposed" }, comments: [] } as unknown as Reviewed;
const task = { key: "sys/tasks/letter", version: 2, title: "Letter", state: "open", is: "to_do", asked_by: ME, own_page: "letter", changed_at: at } as TaskLine;
const work = (more: Partial<WorkPage> = {}): WorkPage => ({ task, is: task.is!, writing: false, may_give: false, boxes_to_add: 0, order: { version: 3, by: ME, at }, ...more });
const plan: PlanShown = { page: { key: "letter", version: 4 }, by: "agents/admin", at, seal: "9f2c", steps: [], questions: [{ number: 1, text: "How many plants?", choices: [], holds: [1] }] as unknown as PlanShown["questions"], unsure: [], may_start: true };

/** With `first`, this person had that one open before the page came. */
function Around({ page: newest, first, onMenu }: { page: Page; first?: Page | undefined; onMenu: (names: string[]) => void }) {
  const [page, setPage] = useState(first ?? newest);
  if (page !== newest) setPage(newest);
  const { state, above, below, menu } = useJudged({ page, policy: undefined, isBehind: false, writing: undefined, isPlain: false, run: undefined, of: undefined, touched: [], does: async () => undefined });
  onMenu(menu.map(({ name }) => name));
  return <>{[state, above, below].map((one, at) => <div key={at}>{one}</div>)}</>;
}
const drawn = (one: Page, { first, more = {} }: { first?: Page; more?: Record<string, unknown> } = {}) => {
  const read = (question: string) => (question in more ? { answer: { value: more[question] }, state: "fresh" } : question === reviewOf("letter", 4) ? { answer: { value: review }, state: "fresh" } : question.startsWith("/v1/job") ? { answer: { value: { task: task.key, is: "plan_waits", plan, tasks: [] } }, state: "fresh" } : {});
  const space = { me: { name: ME, role: "approve" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  let menu: string[] = [];
  const html = renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <Around page={one} first={first} onMenu={(names) => (menu = names)} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
  return { menu, words: html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|") };
};

/// Scenario: work-pages: An agent throws the page away
test("whether a page of work may go to the trash is asked alone, and all else comes back with a no", () => {
  const all: [Partial<WorkPage>, string][] = [
    [{ writing: true, may_give: true }, "Hand over"],
    [{ may_give: true, changed: { version: 4, by: "agents/penna", at } }, "Hand over again"],
    [{ questions: [{ text: "Who gets it?", answers: ["All customers"] }] }, "Who gets it?"],
    [{ task: { ...task, for: ME } }, "Mark as done"],
  ];
  for (const [more, says] of all) {
    expect(drawn(page({ work: work(more) })).words, says).toContain(says);
    const { words, menu } = drawn(page({ work: work(more), asks: "trash" }));
    expect(words).toContain("|penna| wants to put this page into the trash.|");
    expect(words).toContain("|Yes, to the trash|No, it stays|");
    expect(words.match(/trash\b/g), "nothing says it twice").toHaveLength(2);
    expect(words).not.toContain(says);
    // A yes to the words would be a yes to the trash here.
    expect(words).not.toContain("Approve");
    expect(menu).toEqual([]);
  }
});

test("whether a plan may go to the trash is asked alone too", () => {
  const own = { job: { task: task.key, title: "Letter", part: "plan", is: "plan_waits", may_start: true } };
  expect(drawn(page(own)).words).toContain("How many plants?");
  const { words } = drawn(page({ ...own, asks: "trash" }));
  expect(words).toContain("|Yes, to the trash|No, it stays|");
  for (const other of ["How many plants?", "Approve and start", "What happens with your yes"]) expect(words).not.toContain(other);
});

/// Scenario: work-pages: An agent throws the page away
test("after a no the same words are not read once more, and other words are", () => {
  const history = [{ version: 6, by: { person: ME }, at }, { version: 5, by: { agent: "agents/checker" }, at }];
  const now = (more: object) => page({ version: 6, newest: 6, history, ...more });
  const same = { version: 6, since: 4, blocks: [{ shape: "paragraph", text: "Bring plants.", marks: [] }], also: [] };
  const other = { ...same, blocks: [{ shape: "paragraph", text: "Bring 200 plants.", marks: [], change: "new" }] };
  const planned = { job: { task: task.key, title: "Letter", part: "plan", is: "plan_waits", may_start: true } };
  for (const own of [{ work: work({ writing: true, may_give: true }) }, planned]) {
    const after = (news: object) => drawn(now(own), { first: page(own), more: { [reviewOf("letter", 6, 4)]: news } }).words;
    expect(after(same)).not.toContain("I read it");
    expect(after(other)).toContain("I read it");
  }
});

/// Scenario: work-pages: One is not true
test("whoever says yes to a result sees there what is not true", () => {
  const key = "sys/drafts/2026-12-30-1f0c/job/1";
  const boxes = [{ box: "No price in it", ticked: false, seen: { box: "No price in it", is: false, saw: "It names 4 euros", by: "agents/penna", at } }];
  const own = { ...review, evidence: [{ source: "sys/tasks/2026-12-30-1f0c/job" }] };
  const more = { [reviewOf(key, 4)]: own, [taskOf("sys/tasks/2026-12-30-1f0c/job")]: { line: task }, [pageOf("letter")]: page({ work: work({ boxes, task: { ...task, state: "done" } }) }) };
  const { words } = drawn(page({ key, waits: true, standing: "waiting" }), { more });
  expect(words.indexOf("it, and it waits for your yes"), "first what this is").toBeGreaterThan(-1);
  expect(words.indexOf("Not true: It names 4 euros")).toBeGreaterThan(words.indexOf("it, and it waits for your yes"));
  expect(words.indexOf("Not true: It names 4 euros")).toBeLessThan(words.indexOf("Yes, take it"));
  expect(words, "that it came out of its own task is no news").not.toContain("What it was made from");
});
