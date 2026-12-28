import { expect, test } from "vitest";

import type { MandateLine } from "../../client/shapes.ts";
import { beforeTrash } from "./thrown.ts";

test("a mandate below a page that goes to the trash goes on, and the person reads that before", () => {
  const line = (mandate: string, more: Partial<MandateLine> = {}): MandateLine => ({ mandate, title: "Prices", approved: 1, over: false, today: 0, accepted: 0, stopped: 0, corrected: 0, of_last: 0, ...more });
  const paused = { at: "2026-03-01T09:00:00Z", why: "Too many" };
  const { approved: _, ...asked } = line("notes/mandates/asked");
  const mandates = [line("notes/mandates/tea"), line("notes/shop/mandates/rice"), line("mandates/all"), line("notes-of-ben/mandates/tea"), line("notes/mandates/over", { over: true }), line("notes/mandates/paused", { paused }), asked];
  const said = (key: string, isEmpty: boolean) => beforeTrash({ key, from_file: null }, isEmpty, mandates).says;
  expect(said("notes", false)).toBe("What is in it stays there. Mandates in it that go on: 2");
  expect(said("notes/shop", false)).toBe("What is in it stays there. Mandates in it that go on: 1");
  expect([said("teas", false), said("teas", true)]).toEqual(["What is in it stays there", undefined]);
  // The list of mandates is not here yet.
  expect(beforeTrash({ key: "notes", from_file: null }, false)).toEqual({ says: "What is in it stays there" });
});
