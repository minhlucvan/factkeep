import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Told } from "../../client/answers.ts";
import type { Beginning, HandIns, Places, Today } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { NewPageWindow } from "../new-page.tsx";
import { BEGINNING, HAND_INS, TODAY, placesIn } from "../questions.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { Home } from "./index.tsx";

const fresh = (value: unknown): Told => ({ state: "fresh", answer: { value, at: 1 } });
const none: Today = {
  yes: { list: [], total: 0, complete: true },
  mine: { list: [], total: 0, complete: true },
  stopped: { list: [], total: 0, complete: true },
  questions: { list: [], total: 0, complete: true },
  mentions: [],
  mentions_total: 0,
  briefs: [],
  upto: 1,
  complete: true,
};

const waiting = (count: number): Today => ({
  ...none,
  yes: { list: Array.from({ length: count }, (_, at) => ({ at: `2027-01-01T00:0${at}:00Z` })) as never, total: count, complete: true },
});

const page = (key: string, title: string) => ({ key, page: { key, title, opens: true, table: false } as never, below: 0, written: null });

/** The page that a new space starts with, of the person's own, by title and key. */
const OWN: Readonly<Record<string, string>> = { "Start here": "start-here" };
const pageKey = (title: string): string => OWN[title] ?? title.toLowerCase();

/** The starter pages of the handbook, and the key of each. */
const HANDBOOK: Readonly<Record<string, string>> = {
  "About the company": "handbook/about",
  "How we work here": "handbook/how-we-work",
  "Products and services": "handbook/offer",
};
const handbookKey = (title: string): string => HANDBOOK[title] ?? `handbook/${title.toLowerCase().replaceAll(/[^a-z0-9]+/g, "-")}`;

const renderHome = ({
  role = "manage",
  pages = [],
  handbook = [],
  day = none,
  loaded = true,
  name = "people/ana",
}: { role?: "manage" | "read"; pages?: string[]; handbook?: string[] | null; day?: Today; loaded?: boolean; name?: string }): string => {
  const places: Places = { places: pages.map((title) => page(pageKey(title), title)), total: pages.length };
  const starters: Places = { places: (handbook ?? []).map((title) => page(handbookKey(title), title)), total: (handbook ?? []).length };
  const all: Record<string, Told> = {
    ...(loaded ? { [placesIn("")]: fresh(places) } : {}),
    ...(handbook !== null && { [placesIn("handbook")]: fresh(starters) }),
    [TODAY]: fresh(day),
    [HAND_INS]: fresh({ hand_ins: [] } as HandIns),
    [BEGINNING]: fresh({ is_new: pages.length === 0, folders: [] } as Beginning),
  };
  const space = { me: { name, role, title: "My space" }, answers: { read: (question: string) => all[question] ?? { state: "asking" }, watch: () => () => undefined } } as unknown as Space;
  const going = { place: { before: "", path: "/home", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined, settle: () => undefined } as Going;
  const telling: Telling = { say: () => undefined, tell: () => undefined };
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <NewPageWindow>
            <Home />
          </NewPageWindow>
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

/// Scenario: first-day: Home offers a page and lists the pages
test("Home offers a page and lists the pages", () => {
  const html = renderHome({ pages: ["Prices"] });
  expect(html).toContain("data-home");
  expect(html).toContain("Write a page");
  expect(html).toContain("Prices");
  expect(html).toContain("/pages/prices");
  expect(html).not.toContain("waits for you");
  expect(html).not.toContain("Set up ");
});

/// Scenario: first-day: What waits shows only when something waits
test("Home says what waits only when something waits", () => {
  const quiet = renderHome({ pages: ["Prices"] });
  expect(quiet).not.toContain("Open Today");
  const two = renderHome({ pages: ["Prices"], day: waiting(2) });
  expect(two).toContain("2 things wait for you.");
  expect(two).toContain("Open Today");
  expect(two).toContain('href="/today"');
});

/// Scenario: first-day: Someone who may only read
test("someone who may only read sees no writing action", () => {
  const html = renderHome({ role: "read", pages: ["Prices"] });
  expect(html).toContain("Prices");
  expect(html).not.toContain("Write a page");
});

/// Scenario: first-day: No account, key or assistant stands in the first day
test("a new space welcomes without setup, account, key or assistant", () => {
  const html = renderHome({});
  expect(html).toContain("Welcome to Factkeep");
  expect(html).toContain("Write a page");
  expect(html).not.toContain("Set up ");
  expect(html).not.toContain("Open Today");
  expect(html).not.toContain("Add an assistant");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("Keep your key");
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("account");
  expect(html).not.toContain("/marketplace");
});

/// Scenario: tour: A new space offers the tour
test("a new space offers the tour from Get started", () => {
  const html = renderHome({});
  expect(html).toContain("Get started");
  expect(html).toContain("Take the 3-minute tour");
  expect(html).toContain("Six short steps with the real screens: write a page, find it, keep its history, and see how helpers ask first.");
  expect(html).toContain('href="/tour"');
  expect(html).not.toContain("Add an assistant");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("Keep your key");
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("account");
  expect(html).not.toContain("/marketplace");
});

test("Home waits for the page list before offering the tour", () => {
  const html = renderHome({ loaded: false });
  expect(html).toContain("Welcome to Factkeep");
  expect(html).not.toContain("Get started");
  expect(html).not.toContain("Take the 3-minute tour");
});

/// Scenario: tour: A returning space keeps the tour within reach
test("a space with pages keeps the tour within reach", () => {
  const html = renderHome({ pages: ["Prices"] });
  expect(html).toContain("Prices");
  expect(html).toContain("Take the 3-minute tour");
  expect(html).toContain('href="/tour"');
  expect(html.indexOf("Prices")).toBeLessThan(html.indexOf("Take the 3-minute tour"));
  expect(html).not.toContain("Get started");
});

/// Scenario: notes-import: A new space offers Bring in notes
test("a new space offers Bring in notes from Get started", () => {
  const html = renderHome({});
  expect(html).toContain("Get started");
  expect(html).toContain("Bring in notes");
  expect(html).toContain('href="/bring-in"');
  expect(html).not.toContain("Add an assistant");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("Keep your key");
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("account");
  expect(html).not.toContain("/marketplace");
});

/// Scenario: notes-import: An everyday Home keeps Bring in notes within reach
test("an everyday Home keeps Bring in notes within reach", () => {
  const html = renderHome({ pages: ["Prices"] });
  expect(html).toContain("Prices");
  expect(html).toContain("Bring in notes from a folder");
  expect(html).toContain('href="/bring-in"');
  expect(html.indexOf("Prices")).toBeLessThan(html.indexOf("Bring in notes from a folder"));
  expect(html).not.toContain("Get started");
});

/// Scenario: create-a-space: A new space offers Create a space without AI as the default
test("a new space offers Create a space from Get started, without a key or account", () => {
  const html = renderHome({});
  expect(html).toContain("Get started");
  expect(html).toContain("Create a space");
  expect(html).toContain('href="/home?create-space"');
  expect(html).not.toContain("Add an assistant");
  expect(html).not.toContain("Sign in");
  expect(html).not.toContain("Keep your key");
  expect(html).not.toContain("Your key");
  expect(html).not.toContain("account");
  expect(html).not.toContain("/marketplace");
});

/// Scenario: create-a-space: An everyday Home keeps Create a space within reach
test("an everyday Home keeps Create a space within reach of someone who may manage", () => {
  const html = renderHome({ pages: ["Prices"] });
  expect(html).toContain("Create a space");
  expect(html).toContain('href="/home?create-space"');
  expect(html).toContain('href="/bring-in"');
  expect(html.indexOf("Prices")).toBeLessThan(html.indexOf("Create a space"));
  expect(html).not.toContain("Get started");
});

/// Scenario: create-a-space: The form is one dialog over Home from every entry
test("Get started, the quiet link and a returning Home all lead to the one form over Home, not a page of its own", () => {
  for (const html of [renderHome({}), renderHome({ pages: ["Prices"] })]) {
    expect(html).toContain('href="/home?create-space"');
    expect(html).not.toContain('href="/create-space"');
  }
});

test("Home greets the first person as You and not by their key", () => {
  const html = renderHome({ pages: ["Prices"], name: "people/you" });
  expect(html).toContain(", You<");
  expect(html).not.toContain("people/you");
  expect(renderHome({ pages: ["Prices"] })).not.toContain(", people/ana");
});

/// Scenario: company-starters: A new space opens on its Company pages
test("a new space opens on its Company pages", () => {
  const html = renderHome({ pages: ["Start here"], handbook: ["About the company", "How we work here", "Products and services"] });
  // Start here is a page of the person's own, under Your pages and before Company.
  expect(html).toContain('<h2 id="home-pages">Your pages</h2>');
  expect(html).toContain('href="/pages/start-here"');
  expect(html).toContain(">Start here<");
  expect(html).toContain(">Company<");
  expect(html).toContain('<section class="home-pages" aria-labelledby="home-company">');
  expect(html).toContain('<h2 id="home-company">Company</h2>');
  expect(html).toContain("Every person and helper in this space reads these; fill them in as you go.");
  for (const [title, href] of [
    ["About the company", "/pages/handbook/about"],
    ["How we work here", "/pages/handbook/how-we-work"],
    ["Products and services", "/pages/handbook/offer"],
  ] as const) {
    expect(html).toContain(title);
    expect(html).toContain(`href="${href}"`);
  }
  // The welcome and the writing action stand before Your pages and Company, and Company before Get started.
  const [welcome, write, yours, company, start] = [
    html.indexOf("Welcome to Factkeep"),
    html.indexOf("Write a page"),
    html.indexOf("Your pages"),
    html.indexOf(">Company<"),
    html.indexOf(">Get started<"),
  ];
  expect(welcome).toBeGreaterThan(-1);
  expect(write).toBeGreaterThan(-1);
  expect(yours).toBeGreaterThan(-1);
  expect(company).toBeGreaterThan(-1);
  expect(start).toBeGreaterThan(-1);
  expect(welcome).toBeLessThan(write);
  expect(write).toBeLessThan(yours);
  expect(yours).toBeLessThan(company);
  expect(company).toBeLessThan(start);
  expect(html).toContain("Take the 3-minute tour");
  expect(html).toContain("Bring in notes");
  expect(html).toContain("Create a space");
});

/// Scenario: company-starters: Start here does not take the Company away
test("Start here does not take the Company away", () => {
  const html = renderHome({ pages: ["Start here"], handbook: ["About the company", "How we work here", "Products and services"] });
  expect(html).toContain('href="/pages/start-here"');
  expect(html).toContain('<h2 id="home-company">Company</h2>');
  expect(html).toContain("/pages/handbook/about");
  expect(html).toContain(">Get started<");
  expect(html).toContain("Take the 3-minute tour");
  expect(html).not.toContain("Bring in notes from a folder");
});

/// Scenario: company-starters: A page of the person's own takes the Home back
test("a page of the person's own takes the Home back", () => {
  const html = renderHome({ pages: ["Start here", "Prices"], handbook: ["About the company", "How we work here", "Products and services"] });
  expect(html).toContain("Prices");
  expect(html).toContain('href="/pages/prices"');
  expect(html).toContain('href="/pages/start-here"');
  expect(html).not.toContain(">Company<");
  expect(html).not.toContain("Every person and helper in this space reads these");
  expect(html).not.toContain("/pages/handbook/about");
  expect(html).toContain("Take the 3-minute tour");
  expect(html).not.toContain("Get started");
});

test("Home shows no Company section while the handbook is empty or not yet known", () => {
  for (const html of [renderHome({ handbook: [] }), renderHome({ handbook: null })]) {
    expect(html).not.toContain(">Company<");
    expect(html).not.toContain("Every person and helper in this space reads these");
    expect(html).toContain("Welcome to Factkeep");
    expect(html).toContain("Take the 3-minute tour");
  }
});