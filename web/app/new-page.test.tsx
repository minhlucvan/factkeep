import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import type { BriefShown, KindShown, Places } from "../client/shapes.ts";
import { Begin, choicesOf, startsOf } from "./new-page-window.tsx";
import { opened, placeFor } from "./new-page.tsx";

const listed = (key: string, title: string) => ({ key, page: { title, opens: true }, written: null, below: 0 }) as unknown as Places["places"][number];
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");

test("a new page lies in the place that is read, and not in one that has its own way to grow", () => {
  expect(placeFor("shop/prices/coffee")).toBe("shop");
  expect(["handbook/release", "skills/reading", "policies/refunds", "agents/planner", "sys/runs/a", null].map(placeFor)).toEqual(["", "", "", "", "", ""]);
});

// Scenario: web-pages: A brief is opened from elsewhere
test("a brief opens in the same window, wherever its row stands", () => {
  const [show, make] = [vi.fn(), vi.fn()];
  const brief = { brief: "sys/tasks/51d0" } as BriefShown;
  opened("shop/prices", { show, make })(undefined, { brief });
  expect(show.mock.calls).toEqual([["shop", brief]]);
  expect(make).not.toHaveBeenCalled();
});

// Scenario: web-pages: An empty page opens at once
test("the alt key makes an empty page at once, and without it the window opens at the place of the plus", () => {
  const [show, make] = [vi.fn(), vi.fn()];
  const open = opened("shop/prices", { show, make });
  open();
  open("teas");
  open("");
  expect(show.mock.calls).toEqual([["shop", undefined], ["teas", undefined], ["", undefined]]);
  expect(make).not.toHaveBeenCalled();
  open("teas", { isAtOnce: true });
  open(undefined, { isAtOnce: true });
  expect(make.mock.calls).toEqual([["teas"], ["shop"]]);
  expect(show).toHaveBeenCalledTimes(3);
});

// Scenario: web-pages: The menu for a new page
test("the window says what one can begin with, and what each of these brings", () => {
  const html = renderToStaticMarkup(<Begin starts={startsOf(null, "")} why="" onBegin={() => undefined} />);
  expect(plain(html)).toContain("|Begin with|Empty page|Just write|Meeting notes|The day, what we talked about, what we decided|Decision|");
  expect([...html.matchAll(/<b>(.*?)<\/b>/g)].map(([, name]) => name)).toEqual(["Empty page", "Meeting notes", "Decision", "How we do it", "Collection"]);
  expect(html).not.toContain("alert");
});

// Scenario: web-pages: Kinds are the templates
// Scenario: web-pages: A page for the handbook
test("the kinds of the space take the place of the templates, that of the place first", () => {
  const kind = (word: string, name: string, has: string[] = [], places: string[] = []) => ({ key: `types/${word}`, name, has: has.map((name) => ({ name })), places }) as unknown as KindShown;
  const kinds = [kind("decision", "Decision", ["Who decided", "On", "About"]), kind("mandate", "Mandate"), kind("meeting", "Meeting", ["When", "Who was there", "About", "Where"]), kind("policy", "Policy"), kind("project", "Project", ["Looks after it"]), kind("task", "Task"), kind("supplier", "Supplier"), kind("variety", "Variety", ["Plant"], ["teas"])];
  const said = (below: string) => startsOf(kinds, below).map(({ name, says }) => `${name}: ${says}`);
  expect(said("teas")).toEqual(["Empty page: Just write", "Variety: Plant", "Meeting: When, Who was there, About", "Project: Looks after it", "Decision: Who decided, On, About", "Supplier: A title and a text", "Tasks: A list or a board"]);
  expect(said("").slice(0, 3)).toEqual(["Empty page: Just write", "Meeting: When, Who was there, About", "Project: Looks after it"]);
  // How something is done belongs in the handbook, so only there it is offered.
  expect(["handbook", "handbook/shop"].map((below) => said(below)[1])).toEqual(Array(2).fill("How we do it: When you need this, the steps, what often goes wrong"));
  expect(["", "teas", "handbooks"].flatMap(said).filter((one) => one.startsWith("How we do it"))).toEqual([]);
  // While nobody knows whether there are kinds, only what is there in any case.
  expect(startsOf(undefined, "").map(({ name }) => name)).toEqual(["Empty page"]);
});

// Scenario: web-pages: A page did not come to be
test("a refusal stands in the window", () => {
  expect(renderToStaticMarkup(<Begin starts={startsOf(null, "")} why="You may only read here." onBegin={() => undefined} />)).toContain('<p role="alert">You may only read here.</p>');
});

// Scenario: web-pages: A person chooses another place
test("a page can go to each first place, to the one of the plus, and to none", () => {
  const places = [listed("shop", "Shop"), listed("teas", "Teas"), listed("agents", "agents"), listed("handbook", "How we work")];
  expect(choicesOf(places, "shop").map(({ id, name, isChosen }) => [id, name, isChosen])).toEqual([
    ["shop", "Shop", true],
    ["", "Spaces, on its own", false],
    ["teas", "Teas", false],
    ["handbook", "How we work", false],
  ]);
  expect(choicesOf(places, "teas/zhu", listed("teas/zhu", "Zhu")).map(({ name }) => name)).toEqual(["Zhu", "Spaces, on its own", "Shop", "Teas", "How we work"]);
  expect(choicesOf(places, "")[0]).toMatchObject({ id: "", isChosen: true });
});
