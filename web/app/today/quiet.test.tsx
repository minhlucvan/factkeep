import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { MyTasks, Today } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { needsItsPage, Why } from "./review.tsx";
import { Rest, YourDay } from "./today.tsx";

const inSpace = (what: ReactNode): string => {
  const read = () => ({});
  const space = { me: { name: "people/ana", role: "approve" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

const nothing: MyTasks = { this_week: [], this_week_total: 0, later: [], later_total: 0, asked: [], asked_total: 0, done: [] } as unknown as MyTasks;
test("a part of Today that has nothing is not there", () => {
  expect(inSpace(<YourDay mine={nothing} why={undefined} />)).toBe("");
  expect(inSpace(<Rest day={{} as Today} decides />)).toBe("");
  // That something cannot be read is said.
  expect(inSpace(<Rest day={{ unreadable: [{}] } as unknown as Today} decides />)).toContain("1 of what belongs here cannot be read.");
});

test("a view that no longer works has one line that says why and leads to it", () => {
  const html = inSpace(<Rest day={{ views: [{ view: "views/low-stock", title: "What to order", why: "This needs Stock, which was taken off Seed." }] } as unknown as Today} decides={false} />);
  expect(html).toContain('href="/pages/views/low-stock"');
  expect(html).toContain("This needs Stock, which was taken off Seed.");
});

test("what a yes touches is told only if there is something", () => {
  const one = { key: "fairs/spring", version: 1, reaches: [], reaches_total: 0 } as unknown as Parameters<typeof Why>[0]["one"];
  expect(inSpace(<Why one={one} />)).not.toContain("Touches");
  expect(inSpace(<Why one={{ ...one, reaches: [{ key: "fairs/plan", version: 1 }], reaches_total: 1 }} />)).toContain("Touches");
  expect([needsItsPage(one, undefined), needsItsPage({ ...one, before: 2 }, undefined), needsItsPage({ ...one, asks: "trash" }, undefined), needsItsPage(one, { unchecked: true, moved: [] } as never)]).toEqual([false, true, true, true]);
});
