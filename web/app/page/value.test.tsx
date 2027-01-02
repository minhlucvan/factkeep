import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Column, ValueStory } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { endOf, StoryOf } from "./value.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const column: Column = { name: "germination", id: "p-2", called: "Germination", kind: "number" };
const AT = "2026-02-03T09:00:00Z";
// The same as the example that the server has for this answer.
const lake: ValueStory = {
  name: "germination",
  called: "Germination",
  now: { held: "88", by: { agent: "agents/reporter" }, at: AT, version: 4, from: { task: { key: "sys/tasks/1f0c", title: "Test all beans" } } },
  before: [{ held: "96", by: { person: "people/ana" }, at: "2025-02-08T09:00:00Z", version: 1 }],
  used_in: [{ key: "plans/spring", title: "Spring plan" }],
  waits: [{ held: "61", by: { agent: "agents/reporter" }, at: "2026-12-29T07:00:00Z", from: { said: "the test of this morning" }, what: "sys/suggestions/7a", version: 1 }],
};
type Own = Parameters<typeof StoryOf>[0];
const drawn = (more: Partial<Own> = {}) =>
  renderToStaticMarkup(
    <GoingContext value={going}>
      <StoryOf story={lake} column={column} me="people/ana" decides folder={undefined} onTake={() => undefined} {...more} />
    </GoingContext>,
  );
const plain = (html: string) => html.replaceAll(/<\/(?:p|div|li|h3|small|b|button)>/g, " ").replaceAll(/<[^>]+>/g, "").replaceAll(/ +/g, " ").trim();
const now = (more: object): ValueStory => ({ name: "stock", called: "Stock", before: [], now: { ...lake.now, from: undefined, ...more } }) as ValueStory;

/// Scenario: web-pages: A value says where it comes from
test("the window of a value says who wrote it, from what, what stood before, and where it is used", () => {
  const html = drawn();
  expect(plain(html)).toMatch(/^Germination 88 reporter wrote it, .*It comes from the task Test all beans\./);
  expect(plain(html)).toMatch(/Before 96 you, /);
  expect(plain(html)).toContain("Used in Spring plan");
  for (const to of ["/agents/reporter", "/pages/plans/spring"]) expect(html).toContain(`href="${to}"`);
});

test("it says each source, and guesses none", () => {
  const from = (more: object, own: Partial<Own> = {}) => /It comes from [^.]*\./.exec(plain(drawn({ story: now(more), ...own })))?.[0];
  expect(from({ from: { said: "the count of 3 February" } })).toBe("It comes from the count of 3 February.");
  expect(from({ from: { page: { key: "trials/may", title: "May" } } })).toBe("It comes from May.");
  expect(from({ from: "folder" }, { folder: "larkmoor" })).toBe("It comes from the folder larkmoor.");
  expect(from({ by: { person: "people/ben" } })).toBe("It comes from what Ben wrote on this page.");
  expect(from({ by: { person: "people/ana" } })).toBe("It comes from what you wrote on this page.");
});

/// Scenario: web-pages: A waiting value is taken in its window
test("a value that waits can be taken there by whoever decides, and by nobody else", () => {
  expect(plain(drawn())).toContain("61 waits for you, from the test of this morning.");
  expect(drawn()).toContain(">Yes, take it</button>");
  const reader = drawn({ decides: false });
  expect(plain(reader)).toContain("61 waits for the yes of a person, from the test of this morning.");
  expect(reader).not.toContain("<button");
});

test("the end of a line says who wrote a value and when, or that another one waits", () => {
  const says = (more: object, decides = true) => plain(renderToStaticMarkup(<>{endOf({ name: "germination", held: "88", by: { agent: "agents/stock" }, at: AT, ...more }, column, "people/ana", decides)}</>));
  expect(says({})).toMatch(/^stock, /);
  expect(says({ by: { person: "people/ana" } })).toMatch(/^You, /);
  expect(says({ waits: lake.waits![0] })).toBe("61 waits for you");
  expect(says({ waits: lake.waits![0] }, false)).toBe("61 waits");
  // An older server does not say it, and then nothing is guessed.
  expect(endOf({ name: "germination", held: "88" }, column, "people/ana", true)).toBeUndefined();
  expect(endOf({ name: "germination", held: null, by: { agent: "agents/stock" }, at: AT }, column, "people/ana", true)).toBeUndefined();
});
