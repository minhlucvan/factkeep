import type { ComponentProps } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { MandateInWords } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { Terms } from "./terms.tsx";

const version = (number: number, perDay: number, text?: string): MandateInWords => ({ version: number, title: "Tea prices", says: { until: "2026-06-30", covers: { from: ["agents"] }, per_day: perDay }, words: [], checks: [], ...(text !== undefined && { about: { text, by: {} } }) });
const drawn = (own: Partial<ComponentProps<typeof Terms>>) =>
  renderToStaticMarkup(
    <SpaceContext value={{ me: { name: "people/ana", role: "work" } } as unknown as Space}>
      <TellingContext value={{} as Telling}>
        <GoingContext value={{ link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going}>
          <Terms one={{ mandate: "mandates/tea-prices", title: "Tea prices", called: {} }} version={version(3, 60, "Newer.")} blocks={undefined} writes {...own} />
        </GoingContext>
      </TellingContext>
    </SpaceContext>,
  );
const textOf = (html: string) => html.replace(/<[^>]*>/g, "");
const hasButton = (html: string, name: string) => html.includes(`>${name}</button>`);

test("a limit that both changed stands there with both values, and nothing is saved before a look", () => {
  const html = drawn({ draft: { from: version(2, 100, "Why."), typed: { per_day: "50" }, words: "Why. And more." } });
  expect(textOf(html)).toContain("at most 60. You typed at most 50, not saved");
  expect(textOf(html)).toContain("Someone changed this mandate meanwhile.");
  expect(html).toContain(">Why. And more.</textarea>");
  expect([hasButton(html, "Save"), hasButton(html, "Go on with my changes"), hasButton(html, "Leave it")]).toEqual([false, true, true]);
  const next = drawn({ draft: { from: version(3, 60, "Newer."), typed: { per_day: "50" } } });
  expect(textOf(next)).toContain("at most 50, not saved");
  expect(hasButton(next, "Save")).toBe(true);
});

test("after a no the typed text stays, also if nothing stands there", () => {
  const typed = { from: version(2, 100, "Why."), typed: { per_day: "50" }, words: "Why. And more." };
  expect(textOf(drawn({ version: version(1, 20, "Old."), draft: typed }))).toContain("A person said no to the version that you had.");
  const gone = drawn({ version: typed.from, writes: false, isGone: true, draft: typed });
  expect(textOf(gone)).toContain("You typed at most 50, not saved");
  expect(gone).toContain(">Why. And more.</textarea>");
  expect([hasButton(gone, "Save"), hasButton(gone, "Go on with my changes")]).toEqual([false, false]);
});

test("nobody writes words over words that they may not read", () => {
  const html = drawn({ version: version(3, 60), hidesWords: true });
  expect(textOf(html)).toContain("The words of a version that waits are only for who may approve.");
  expect(html).not.toContain("Write some");
  const moved = drawn({ version: version(3, 60), hidesWords: true, draft: { from: version(2, 60, "Why."), typed: {}, words: "Mine." } });
  expect(moved).toContain(">Mine.</textarea>");
  expect(hasButton(moved, "Go on with my changes")).toBe(false);
});

test("where a mandate works is the name of the place, and one press leads there", () => {
  const says = (scope: string) => ({ until: "2026-06-30", covers: { scope, from: ["agents"] } });
  for (const writes of [true, false]) {
    const html = drawn({ writes, version: { ...version(3, 60), says: says("notes/suppliers") } });
    expect(html).toMatch(/<a [^>]*href="[^"]*notes\/suppliers"[^>]*><bdi>Suppliers<\/bdi><\/a>/);
    expect(textOf(html)).not.toContain("notes/suppliers");
  }
  expect(textOf(drawn({ version: { ...version(3, 60), says: says("notes/suppliers") }, was: says("old/suppliers") }))).toContain("Suppliers, was Suppliers (old/suppliers)");
});
