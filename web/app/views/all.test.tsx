import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { ShownView, ViewLine } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import type { Space } from "../../client/space.ts";
import { Company } from "../frame/index.tsx";
import { offersFor, viewsOf } from "../offers.ts";
import { AGENTS, AT_WORK, placesIn, tasksOf, VIEWS, viewOf } from "../questions.ts";
import { GoingContext, OpeningContext, SpaceContext, TellingContext, type Going, type Opening, type Telling } from "../using.tsx";
import { isView } from "../words.ts";
import { linesOf, OneView, ViewOnPage, ViewsHere } from "./index.tsx";
import { onlyForMe } from "./making.ts";
import { View } from "./view.tsx";

const LOW: ViewLine = { view: "views/low-stock", title: "What to order", approved: 1 };
const DRAFT: ViewLine = { view: "views/spring", title: "Spring", waits: 1 };
const shown: ShownView = { view: { key: LOW.view, version: 1 }, title: LOW.title, at: "2026-12-30T09:00:00Z", show: [{ look: "text", text: "Inside" }] };

/** Draws it for somebody to whom the server answers this. */
function drawn(what: ReactNode, answers: Record<string, unknown>, role = "approve", refused: Record<string, unknown> = {}): string {
  const read = (question: string) => ({ ...(question in answers && { answer: { at: 1, value: answers[question] } }), why: refused[question] });
  const space = { me: { name: "people/ana", role }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { place: { before: "", path: "/today", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(<SpaceContext value={space}><GoingContext value={going}><TellingContext value={{} as Telling}><OpeningContext value={{} as Opening}>{what}</OpeningContext></TellingContext></GoingContext></SpaceContext>);
}
const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").trim();
const open = (line: ViewLine, answer: ShownView, isDraft = false, role?: string) =>
  drawn(<OneView name={line.view} query={new URLSearchParams()} />, { [VIEWS]: { views: [line] }, [viewOf({ view: line.view, set: {}, ...(isDraft && { draft: true }) })]: answer }, role);

test("the page of all views has one line for each, and each leads to its view", () => {
  const html = drawn(<ViewsHere />, { [VIEWS]: { views: [LOW, DRAFT, { ...LOW, view: "views/old", title: "Old", is_off: true }] } });
  for (const says of ["What to order", "Approved", "Spring", "Waits for a yes", "Old", "Off"]) expect(html).toContain(says);
  expect(html).toContain('href="/pages/views/low-stock"');
  expect(html, "no view is on top of a kind").not.toContain("On top of");
  const { columns, rows } = linesOf([LOW, { ...LOW, top_of: "types/seed" }], { "types/seed": "Seed" });
  expect(columns?.map(({ name }) => name)).toEqual(["View", "On top of", "State"]);
  expect(rows?.map(({ cells }) => cells[1])).toEqual([{}, { words: ["Seed"], leads: ["types/seed"] }]);
});

test("what an agent was asked for has a line and a page at its address, until the draft is there", () => {
  const task = { key: "sys/tasks/a1", version: 1, title: "Spring orders", state: "open", stage: "ready", asked_by: "people/ana", scope: DRAFT.view, changed_at: shown.at };
  const lines = { lines: [task] };
  const own = <OneView name={DRAFT.view} query={new URLSearchParams()} />;
  const [all, one] = [tasksOf({ scope: "views", asked_by: "people/ana" }), tasksOf({ scope: DRAFT.view, asked_by: "people/ana" })];
  const list = drawn(<ViewsHere />, { [VIEWS]: { views: [] }, [all]: lines });
  expect(words(list)).toContain("Spring orders Nobody has begun");
  expect(list).toContain('href="/pages/views/spring"');
  const page = drawn(own, { [VIEWS]: { views: [] }, [one]: lines });
  expect(words(page)).toContain("Nobody has begun. Open the task");
  expect(page).toContain('href="/t/a1"');
  expect(words(drawn(own, { [VIEWS]: { views: [DRAFT] }, [one]: lines }))).not.toContain("Nobody has begun");
});

test("a new view is offered only to whoever may ask, and only if there is an agent", () => {
  const agent = { agent: "agents/buyer", approved: 1, seat: { place: "writes" }, stands: "in" };
  const page = (agents: object[], role?: string) => words(drawn(<ViewsHere />, { [VIEWS]: { views: [] }, [AGENTS]: { agents }, [AT_WORK]: { agents: [] } }, role));
  expect([page([agent], "work"), page([], "work"), page([agent], "read")]).toEqual(["No views yet. New view", "No views yet.", "No views yet."]);
});

test("Views stand under Company as soon as this person may read one", () => {
  const side = (views: ViewLine[]) => drawn(<Company />, { [placesIn("")]: { places: [{ key: "views", page: null, below: 1, is_collection: false, written: null }], total: 1 }, [VIEWS]: { views } });
  expect(side([LOW])).toContain('href="/pages/views"');
  // Something lies there, and it can be a draft that is not theirs.
  expect(side([])).not.toContain("Views");
});

test("a view that waits is seen before the yes, and only a person who decides gets the button", () => {
  const waits = { version: 1, by: "agents/buyer", at: shown.at, reads: "It reads Stock of all Seed pages. It changes nothing." };
  const html = words(open(DRAFT, { ...shown, title: "Spring", waits }, true));
  expect(html).toContain("Spring");
  expect(html).toContain("Inside");
  // What asks for the yes comes with a part of its own, a moment later.
  expect(words(open(LOW, shown))).toContain("Inside");
});

test("a view that is off shows nothing, also on its own page", () => {
  const html = open({ ...LOW, is_off: true }, shown);
  expect(html).toContain("It is off");
  expect(html).not.toContain("Inside");
});

test("a view that was taken away is not drawn from the answer of before", () => {
  const question = viewOf({ view: LOW.view, set: {} });
  const html = drawn(<OneView name={LOW.view} query={new URLSearchParams()} />, { [VIEWS]: { views: [LOW] }, [question]: shown }, "approve", { [question]: new Refusal(404, { code: "not_found", message: "there is nothing" }) });
  expect(html).not.toContain("Inside");
  expect(html).toContain('role="alert"');
});

test("on top of a page a view has no name, and its settings stay", () => {
  const it: ShownView = { ...shown, can_set: [{ name: "below", label: "Below", type: "number", now: 5 }] };
  expect(words(drawn(<View it={it} isAlone />, {}))).toBe("Below 5 Inside");
  expect(words(drawn(<View it={shown} isAlone />, {}))).toBe("Inside");
  expect(drawn(<View it={{ ...shown, is_off: true }} isAlone />, {}), "it leaves no trace there").toBe("");
});

test("a page offers a view only if there is one that others would see too", () => {
  const views = viewsOf([LOW, DRAFT, { ...LOW, view: "views/old", is_off: true }]);
  expect(views).toEqual([{ id: "put view views/low-stock", sign: "gallery", name: "What to order" }]);
  const has = (isThere: boolean) => offersFor({}, isThere).some(({ id }) => id === "view");
  expect([has(true), has(false)]).toEqual([true, false]);
});

test("only what stands right below the views is one", () => {
  expect(["views/low-stock", "views", "views/a/b", "shop/views/a"].map(isView)).toEqual([true, false, false, false]);
});

test("a view only for me says Yours in the list, on its page, and when the view for all changed", () => {
  const line: ViewLine = { ...LOW, title: "My low", yours: true };
  const { columns, rows } = linesOf([line], {});
  expect(columns?.map(({ name }) => name)).toEqual(["View", "State"]);
  expect(rows?.[0]?.cells[0]?.words).toEqual(["My low", "Yours"]);
  const html = open(line, { ...shown, title: "My low", yours: true });
  expect(words(html)).toContain("Yours");
  expect(words(html)).toContain("Look at the one for all");
  expect(words(html)).not.toContain("Keep mine");
  const changed = { ...shown, title: "My low", yours: true, all_changed: "2026-12-03T09:00:00Z" };
  const note = drawn(<OneView name={line.view} query={new URLSearchParams()} />, { [VIEWS]: { views: [line] }, [viewOf({ view: line.view, set: {} })]: changed });
  expect(words(note)).toContain("The view for all changed on 3 December 2026.");
  expect(words(note)).toContain("Take it");
  expect(words(note)).toContain("Keep mine");
  // The one for all offers the reader's own when there is one.
  expect(words(open(LOW, { ...shown, has_mine: true }))).toContain("Look at mine");
  // One that only she ever made has no one for all to look at.
  const only: ViewLine = { view: "views/only-mine", title: "Mine only", yours: true };
  const personal = drawn(<OneView name={only.view} query={new URLSearchParams()} />, { [VIEWS]: { views: [only] }, [viewOf({ view: only.view, set: {} })]: { ...shown, title: "Mine only", yours: true } });
  expect(words(personal)).toContain("Yours");
  expect(words(personal)).not.toContain("Look at the one for all");
});

/// Scenario: views: A view only for me
test("a person says Only for me where the view or its draft stands", () => {
  const file = "view = 1\ntitle = \"Spring\"\n";
  expect(onlyForMe("views/spring", file)).toEqual({ path: "/v1/do/view.save", body: { view: "views/spring", file, only_for_me: true } });
  const withFile = (line: ViewLine, answer: ShownView, asked: object, role = "work") =>
    drawn(
      <OneView name={line.view} query={new URLSearchParams()} />,
      {
        [VIEWS]: { views: [line] },
        [viewOf({ view: line.view, set: {}, ...asked })]: answer,
        [viewOf({ view: line.view, set: {}, ...asked, file: true })]: { ...answer, file },
      },
      role,
    );
  const waits = { version: 2, by: "agents/buyer", at: shown.at, reads: "It reads all pages below `shop`. It changes nothing." };
  const draft: ViewLine = { view: "views/spring", title: "Spring", waits: 2 };
  const draftAnswer: ShownView = { ...shown, title: "Spring", view: { key: draft.view, version: 2 }, waits, file };
  // A waiting draft offers it to whoever may write, even when they may not approve.
  const waiting = withFile(draft, draftAnswer, { draft: true });
  expect(words(waiting)).toContain("Only for me");
  expect(waiting).toContain('<button type="button" class="button quiet">Only for me</button>');
  // An approved view offers it beside its title, to whoever may write.
  const approved = withFile(LOW, { ...shown, file }, {});
  expect(approved).toContain('<button type="button" class="button quiet">Only for me</button>');
  // Whoever may only read is offered no such thing.
  expect(words(withFile(LOW, { ...shown, file }, {}, "read"))).not.toContain("Only for me");
  expect(words(withFile(draft, draftAnswer, { draft: true }, "read"))).not.toContain("Only for me");
  // Once the view is theirs, it says Yours and offers no second copy.
  const mine = withFile({ ...LOW, yours: true }, { ...shown, yours: true }, {});
  expect(words(mine)).toContain("Yours");
  expect(words(mine)).not.toContain("Only for me");
});

test("Only for me is offered where a view stands on a page too", () => {
  const view = "views/low";
  const main = viewOf({ view, on: "notes/may", set: {} });
  const withFile = viewOf({ view, on: "notes/may", set: {}, file: true });
  const answer = { ...shown, view: { key: view, version: 1 } };
  const html = drawn(<ViewOnPage view={view} on="notes/may" title="Low" />, { [main]: answer, [withFile]: { ...answer, file: "view = 1\ntitle = \"Low\"\n" } });
  expect(html).toContain('<button type="button" class="button quiet">Only for me</button>');
  // Whoever may only read is offered no such thing.
  expect(words(drawn(<ViewOnPage view={view} on="notes/may" title="Low" />, { [main]: answer }, "read"))).not.toContain("Only for me");
  // Once this reader has their own, the block offers no second copy.
  expect(words(drawn(<ViewOnPage view={view} on="notes/may" title="Low" />, { [main]: { ...answer, yours: true, has_mine: true } }))).toContain("Yours");
  expect(words(drawn(<ViewOnPage view={view} on="notes/may" title="Low" />, { [main]: { ...answer, yours: true, has_mine: true } }))).not.toContain("Only for me");
});
