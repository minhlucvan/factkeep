import { expect, test } from "vitest";

import type { Followable } from "../client/shapes.ts";
import { startsFor } from "./starting.tsx";

const page = (title: string): Followable => ({ page: { key: title, version: 1 }, title, steps: 4, going: 0 });
const all = [page("How we release"), page("How we take a photo")];

test("a word of a page that work can follow offers to start it", () => {
  const found = (words: string) => startsFor(all, words).map(({ title }) => title);
  expect(found("release 14")).toEqual(["How we release"]);
  expect(found("RELEASE")).toEqual(["How we release"]);
  // Short words stand in every title.
  expect([found("how we"), found(""), found("coffee")]).toEqual([[], [], []]);
});
