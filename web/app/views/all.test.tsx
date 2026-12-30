import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { ShownView, ViewLine } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import type { Space } from "../../client/space.ts";
import { Company } from "../frame/places.tsx";
import { offersFor, viewsOf } from "../page/editor/offers.ts";
import { AGENTS, AT_WORK, placesIn, tasksOf, VIEWS, viewOf } from "../questions.ts";
import { GoingContext, OpeningContext, SpaceContext, TellingContext, type Going, type Opening, type Telling } from "../using.tsx";
import { isView } from "../words.ts";
import { linesOf, OneView, ViewsHere } from "./index.tsx";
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
