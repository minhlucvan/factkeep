import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { WorkPage } from "../../client/handed.ts";
import type { Space } from "../../client/space.ts";
import type { Rows } from "../folder/index.tsx";
import { FOLLOWABLE, journalOf, placesIn } from "../questions.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { InsideSpace, isIn, isListOf, isSpace, standsInTable, tableAddress } from "./inside.tsx";

const rows = (more: object = {}) => ({ all: 3, collection: { format: 1 }, columns: [], view: { id: "", name: "All", layout: "table" }, ...more }) as unknown as Rows;

const price = { id: "price", name: "Price", called: "Price", kind: "number" };

/// Scenario: web-pages: A place of the first level is read as a space
test("a first place with plain pages in it is a space, and nothing that somebody made a list of", () => {
  expect(isSpace("website", rows())).toBe(true);
  expect(isSpace("website/releases", rows())).toBe(false);
  expect(isSpace("website", rows({ all: 0 }))).toBe(false);
  // The page of a piece of work stands on the first level too, and people put files in it.
  expect(isSpace("website", rows(), {} as WorkPage)).toBe(false);
  expect(isSpace("website", rows(), null)).toBe(true);
  expect(["handbook", "skills", "policies", "mandates"].map((key) => isSpace(key, rows()))).toEqual([false, false, false, false]);
  expect(isSpace("website", rows({ collection: { format: 1, views: [{ id: "a", name: "All", layout: "list" }] } }))).toBe(false);
  expect(isSpace("website", rows({ columns: [price] })), "nobody would see the prices").toBe(false);
  expect(isSpace("website", rows({ columns: [{ ...price, empty: true }] }))).toBe(true);
  expect(tableAddress("website", rows())).toBe("/pages/website?view=All");
});

/// Scenario: web-pages: A table of pages with values
test("pages with values stand in a table, and a page with one takes the whole width", () => {
  expect(standsInTable("website/teas", rows({ columns: [price] }))).toBe(true);
  expect(standsInTable("website", rows({ columns: [price] }))).toBe(true);
  // Names alone need no room, and a page of a space shows its pages in lines.
  expect(standsInTable("website/teas", rows())).toBe(false);
  expect(standsInTable("website/teas", rows({ all: 0, columns: [price] }))).toBe(false);
});

/// Scenario: web-pages: A list of works opens slowly
test("nobody can say that a page is no list before both answers are here", () => {
  const works = { value: { is_list: true } };
  const plain = { value: {} };
  const views = { value: rows({ collection: { format: 1, views: [{ id: "a", name: "All", layout: "list" }] } }) };
  expect(isListOf({ value: rows() }, {}), "the works are not known yet").toBeUndefined();
  expect(isListOf({}, plain)).toBeUndefined();
  expect(isListOf({ value: rows() }, works)).toBe(true);
  expect(isListOf({}, works)).toBe(true);
  expect(isListOf(views, {})).toBe(true);
  expect(isListOf({ value: rows() }, plain)).toBe(false);
  expect(isListOf({ why: new Error("gone") }, { why: new Error("gone") }), "a refusal keeps nobody from writing").toBe(false);
});

test("an act belongs to a space if one of its pages lies there", () => {
  const at = (...keys: string[]) => ({ pages: keys.map((key) => ({ key, version: 1 })) });
  expect([at("website"), at("shop/tea", "website/news/a"), at("websites/a"), at(), { under: "website/news" }].map((one) => isIn("website", one))).toEqual([true, true, false, false, true]);
});

const drawn = (answers: Record<string, unknown>, role = "approve", isNamed = false) => {
  const read = (question: string) => (question in answers ? { answer: { at: 1, value: answers[question] }, state: "fresh" } : {});
  const space = { me: { name: "people/ana", role }, answers: { read, watch: () => () => undefined } } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={going}>
          <InsideSpace place="website" isNamed={isNamed} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
};
const page = (title: string, more: object = {}) => ({ title, opens: true, version: 1, by: {}, at: "", ...more });
const answers = {
  [FOLLOWABLE]: { pages: [], complete: true, upto: 1 },
  [placesIn("website")]: {
    places: [
      { key: "website/release", page: page("How we release", { about: "All of it goes out in one go." }), below: 1, written: null },
      { key: "website/news", page: page("News", { about: "What is new." }), below: 2, written: null, is_collection: true },
    ],
    total: 2,
  },
  [journalOf(null)]: {
    entries: [
      { at: "2026-02-06T09:00:00Z", by: "people/ben", act: "did", title: "News", pages: [{ key: "website/news", version: 1 }] },
      { at: "2026-02-06T08:00:00Z", by: "people/ben", act: "did", title: "Tea", pages: [{ key: "shop/tea", version: 1 }] },
    ],
    upto: 1,
    complete: true,
  },
};

/// Scenario: web-pages: A place of the first level is read as a space
test("a space shows its own pages, what each is about, and only what was done here", () => {
  const html = drawn(answers);
  expect(html).toContain("All of it goes out in one go.");
  expect(html, "a collection says how many it has").toContain("2 pages");
  expect(html).not.toContain("What is new.");
  expect(html).toContain("wrote");
  expect(html).not.toContain("Tea");
  expect(html).toContain("+ New page");
  expect(drawn(answers, "read")).not.toContain("+ New page");
  // The text has a line for each of them, and only what was done is not said yet.
  const short = drawn(answers, "approve", true);
  expect(short).not.toContain("How we release");
  expect(short).toContain("wrote");
});
