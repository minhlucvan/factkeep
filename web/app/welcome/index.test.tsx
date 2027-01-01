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

const renderHome = ({
  role = "manage",
  pages = [],
  day = none,
  loaded = true,
}: { role?: "manage" | "read"; pages?: string[]; day?: Today; loaded?: boolean }): string => {
  const places: Places = { places: pages.map((title) => page(title.toLowerCase(), title)), total: pages.length };
  const all: Record<string, Told> = {
    ...(loaded ? { [placesIn("")]: fresh(places) } : {}),
    [TODAY]: fresh(day),
    [HAND_INS]: fresh({ hand_ins: [] } as HandIns),
    [BEGINNING]: fresh({ is_new: pages.length === 0, folders: [] } as Beginning),
  };
  const space = { me: { name: "people/ana", role, title: "My space" }, answers: { read: (question: string) => all[question] ?? { state: "asking" }, watch: () => () => undefined } } as unknown as Space;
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
  expect(html).toContain('href="/create-space"');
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
  expect(html).toContain('href="/create-space"');
  expect(html).toContain('href="/bring-in"');
  expect(html.indexOf("Prices")).toBeLessThan(html.indexOf("Create a space"));
  expect(html).not.toContain("Get started");
});