import { expect, test } from "vitest";

import { besideIn, withBeside } from "./beside.ts";

const at = (path: string, query = "") => ({ before: "/s/tea", path, query: new URLSearchParams(query) });

/// Scenario: web-pages: A row opens beside its table
test("a row opens beside its table, and the address says both, with the view that was chosen", () => {
  expect(withBeside(at("/pages/teas", "view=v2&sort=-stock"), "teas/zhu")).toBe("/pages/teas?view=v2&sort=-stock&beside=teas%2Fzhu");
  expect(withBeside(at("/pages/teas", "beside=teas%2Fzhu"), "teas/hill"), "another row takes its place").toBe("/pages/teas?beside=teas%2Fhill");
  expect(withBeside(at("/pages/teas", "view=v2&beside=teas%2Fzhu"), undefined)).toBe("/pages/teas?view=v2");
  expect(withBeside(at("/pages/teas", "beside=teas%2Fzhu"), undefined)).toBe("/pages/teas");
});

test("a list that is on no page of its own leads to the page itself", () => {
  expect(withBeside(at("/today"), "teas/zhu")).toBeUndefined();
  expect(withBeside(at("/pages"), "teas/zhu")).toBeUndefined();
});

test("the page beside is no part of the view, and only a key is one", () => {
  const read = besideIn(new URLSearchParams("view=v2&beside=teas%2Fzhu"));
  expect([read.beside, String(read.rest)]).toEqual(["teas/zhu", "view=v2"]);
  expect(besideIn(new URLSearchParams("beside=..%2Fsign-in%3Fx")).beside).toBeUndefined();
  expect(besideIn(new URLSearchParams("")).beside).toBeUndefined();
});
