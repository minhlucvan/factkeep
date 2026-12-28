import { expect, test } from "vitest";

import type { MandateInWords, MandateSays } from "../../client/shapes.ts";
import { type Draft, draftOn, goOn } from "./draft.ts";

const LITTLE = { rule: "moves-at-most", percent: 20 };
const says = (own: Partial<MandateSays> = {}): MandateSays => ({ until: "2026-06-30", covers: { scope: "shop/market", from: ["agents/reader"] }, per_day: 100, check: [LITTLE, { rule: "new-only" }], ...own });
const version = (number: number, own: Partial<MandateSays> = {}, more: Partial<MandateInWords> = {}): MandateInWords => ({ version: number, title: "Tea prices", says: says(own), words: [], checks: [], about: { text: "Why.", by: {} }, ...more });
const draft = (typed: Draft["typed"], more: Partial<Draft> = {}): Draft => ({ from: version(2), typed, ...more });

test("a newer version comes while somebody types on one that waits", () => {
  const typed = draft({ per_day: "50" }, { words: "Why. And more.", title: "Tea" });
  expect(draftOn(typed, version(2))).toEqual({ isMoved: false, changes: { per_day: { per_day: 50 } }, lost: [], words: "Why. And more.", title: "Tea", open: 3 });
  // The newer one changed the same limit. Both can be shown, and what was typed waits for a look at the newer one.
  const newer = version(3, { per_day: 60 });
  expect(draftOn(typed, newer)).toMatchObject({ isMoved: true, changes: { per_day: { per_day: 50 } }, open: 3 });
  const next = goOn(typed, newer);
  expect(next).toMatchObject({ from: { version: 3 }, typed: { per_day: "50" }, words: "Why. And more.", title: "Tea" });
  expect(draftOn(next as Draft, newer)).toMatchObject({ isMoved: false, open: 3 });
});

test("a yes or a no comes while somebody types", () => {
  const typed = draft({ sample: "9" });
  // After a yes it is the same version, and they saw all of it.
  expect(draftOn(typed, version(2))).toMatchObject({ isMoved: false, open: 1 });
  // After a no the approved one stands again, or nothing does.
  expect(draftOn(typed, version(1))).toMatchObject({ isMoved: true, changes: { sample: { sample: 9 } }, open: 1 });
  expect(draftOn(typed, undefined)).toMatchObject({ isMoved: true, changes: { sample: { sample: 9 } }, open: 1 });
});

test("a limit of a check goes on only at the same check", () => {
  const typed = draft({ "check-0": "5" });
  const swapped = version(3, { check: [{ rule: "new-only" }, LITTLE] });
  expect(draftOn(typed, swapped)).toMatchObject({ changes: { "check-1": { check: [{ rule: "new-only" }, { ...LITTLE, percent: 5 }] } }, lost: [], open: 1 });
  expect(goOn(typed, swapped)?.typed).toEqual({ "check-1": "5" });
  // Where it is gone, or nobody can tell which it was, it is only told.
  const lost = [{ name: "Changes only a little", words: "by at most 5 percent, up or down" }];
  for (const check of [[{ rule: "new-only" }], [LITTLE, LITTLE]]) expect(draftOn(typed, version(3, { check })), JSON.stringify(check)).toMatchObject({ changes: {}, lost, open: 1 });
  expect(goOn(typed, version(3, { check: [] }))).toBeUndefined();
  const unread = version(3);
  delete unread.says;
  expect(draftOn(draft({ per_day: "50" }), unread)).toMatchObject({ lost: [{ name: "Changes a day", words: "at most 50" }], open: 1 });
});

test("what stands there anyway is no change", () => {
  const typed = draft({ per_day: "60", sample: "9" }, { words: "New words.", title: " Tea " });
  const same = version(3, { per_day: 60, sample: 9 }, { title: "Tea", about: { text: "New words.", by: {} } });
  expect(draftOn(typed, same)).toEqual({ isMoved: true, changes: {}, lost: [], open: 0 });
  // Words that were only opened, and not changed, are not put over newer ones.
  expect(draftOn(draft({}, { words: "Why." }), version(3, {}, { about: { text: "Newer.", by: {} } }))).toMatchObject({ open: 0 });
  // To take all words away is a change.
  expect(draftOn(draft({}, { words: "" }), version(3))).toMatchObject({ words: "", open: 1 });
});
