import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { HandInRead, HandInShown, Today } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { waitsForMe } from "../waits.ts";
import { allThatWaits, countOf } from "./going.ts";
import { actsAlone, Handed, readNow } from "./hand-in.tsx";
import { handedRow } from "./rows.ts";

const RULE = "A new rule of Order: “When it is paid, tell the kitchen”. What it does: it writes to the kitchen.";
const one: HandInRead = {
  key: "sys/hand-ins/5f0c",
  version: 1,
  title: "Orders know what they weigh",
  by: "agents/keeper",
  at: "2026-12-30T08:00:00Z",
  shown: "a1",
  differs: [
    { how: "changed", key: "types/tea", says: "Tea, Stock: its unit is kg now.", look: false },
    { how: "new", key: "types/order", says: "A new kind: Order, with Weight.", more: ["Weight: it is a number."], look: false },
    { how: "new", key: "types/order", says: RULE, look: true },
    { how: "gone", key: "types/tea", says: "Tea no longer has Shelf.", look: true },
  ],
  texts: [{ what: "The page of Tea", before: "Old words", now: "Other words" }],
};
const day = { yes: { list: [], total: 0, complete: true }, upto: 1, complete: true } as unknown as Today;

const drawn = (value: HandInRead | undefined, state = "fresh"): string => {
  const read = () => (value ? { state, answer: { value } } : { state: "asking" });
  const space = { me: { name: "people/ana", role: "approve" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  const within = (what: ReactNode) => (
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>
  );
  return renderToStaticMarkup(within(<Handed one={one} head={<h1>It</h1>} name="It" onDone={() => undefined} />));
};
const yes = />Yes <kbd>Y<\/kbd>/;

/// Scenario: space-code: It waits in Today
test("one line in Today says who wants to change how the space is built, and it is counted", () => {
  const { name, says } = handedRow(one, "people/ana");
  expect([name, says]).toEqual(["keeper wants to change how the space is built", ["Orders know what they weigh"]]);
  expect(handedRow({ ...one, by: "people/ana" }, "people/ana").name).toBe("You want to change how the space is built");
  // Whoever may not read a part of it hears neither the title nor what is not said to them.
  const { title: _, by: __, ...bare } = one;
  const closed: HandInShown = { ...bare, closed: "something here is closed to you" };
  expect(handedRow(closed, "people/ana")).toMatchObject({ name: "Someone wants to change how the space is built", says: ["Something here is closed to you."] });
  const things = allThatWaits(day, true, undefined, [], [one]);
  expect(things.map(({ id, is }) => [id, is])).toEqual([[one.key, "handed"]]);
  expect(countOf(things)).toBe(waitsForMe(day, true, [one]));
  expect(allThatWaits(day, false, undefined, [], [one])).toEqual([]);
  expect(waitsForMe(day, false, [one])).toBe(0);
});

/// Scenario: space-code: It waits in Today
test("it lists what is new, what changes and what goes, and marks what acts by itself", () => {
  const page = drawn(one);
  const at = [">New<", "A new kind: Order", "Weight: it is a number.", "Acts by itself", ">Changed<", "its unit is kg now", ">Gone<", "Look closely", "no longer has Shelf", "The page of Tea", "Old words", "Other words"].map((words) => page.indexOf(words));
  expect(at.every((place) => place > 0)).toBe(true);
  expect(at).toEqual(at.toSorted((one, other) => one - other));
  expect(page).toMatch(yes);
  expect(page).toContain("No, and say why");
  // A property with such a name does nothing, and a rule that goes does nothing any more.
  expect(one.differs!.map(actsAlone)).toEqual([false, false, true, false]);
  expect(actsAlone({ how: "changed", key: "types/tea", says: "A check of Tea changes. Before: a. Now: b", look: true })).toBe(true);
  expect(actsAlone({ how: "gone", key: "types/tea", says: "A rule of Tea goes: a", look: true })).toBe(false);
  expect(actsAlone({ how: "new", key: "types/tea", says: `${RULE} It is switched off.`, look: true })).toBe(false);
});

/// Scenario: space-code: Nothing to say yes to
test("what is closed or out of date is one sentence and no yes, and a no is still there", () => {
  const { differs: _, texts: __, ...bare } = one;
  const closed = drawn({ ...bare, closed: "something here is closed to you" });
  expect(closed).toContain("Something here is closed to you.");
  const stuck = drawn({ ...one, stuck: "this was changed since it was handed in: ask whoever handed it in to get the space again" });
  expect(stuck).toContain("This was changed since it was handed in");
  for (const page of [closed, stuck]) {
    expect(page).not.toMatch(yes);
    expect(page).toContain("No, and say why");
  }
  expect(drawn(undefined)).not.toMatch(yes);
});

/// Scenario: space-code: Something moved while it was read
test("what a person reads stays until they ask for the new state, and only what has a yes is held back", () => {
  const other = { ...one, shown: "b2" };
  expect(readNow(undefined, one)).toEqual({ shown: one, isOlder: false });
  expect(readNow(one, other)).toEqual({ shown: one, isOlder: true });
  // The same told again may replace it.
  const again = { ...one };
  expect(readNow(one, again).shown).toBe(again);
  // Where there is no yes any more, nobody can say yes to what they did not see, so it stands there at once.
  const stuck = { ...other, stuck: "this was changed" };
  expect(readNow(one, stuck)).toEqual({ shown: stuck, isOlder: false });
  expect(readNow(one, undefined)).toEqual({ shown: one, isOlder: false });
});
