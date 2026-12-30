import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { WorkPage } from "../../client/handed.ts";
import type { PlanShown } from "../../client/jobs.ts";
import type { Page, Reviewed, TaskLine } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { reviewOf } from "../questions.ts";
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

function Around({ page, onMenu }: { page: Page; onMenu: (names: string[]) => void }) {
  const { state, above, below, menu } = useJudged({ page, policy: undefined, isBehind: false, writing: undefined, isPlain: false, run: undefined, of: undefined, touched: [], does: async () => undefined });
  onMenu(menu.map(({ name }) => name));
  return <>{[state, above, below].map((one, at) => <div key={at}>{one}</div>)}</>;
}
const drawn = (one: Page) => {
  const read = (question: string) => (question === reviewOf("letter", 4) ? { answer: { value: review }, state: "fresh" } : question.startsWith("/v1/job") ? { answer: { value: { task: task.key, is: "plan_waits", plan, tasks: [] } }, state: "fresh" } : {});
  const space = { me: { name: ME, role: "approve" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  let menu: string[] = [];
  const html = renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <Around page={one} onMenu={(names) => (menu = names)} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
  return { menu, words: html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|") };
};

// Scenario: work-pages: An agent throws the page away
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
