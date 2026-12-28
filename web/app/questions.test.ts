import { expect, test } from "vitest";

import { folderAddress, newAddress, placeIn } from "./questions.ts";

test("each place has one address, whether it is a page or a folder", () => {
  expect(folderAddress("teas/green")).toBe("/pages/teas/green");
  expect(folderAddress("teas", [["view", "v-2"], ["v", "3"]])).toBe("/pages/teas?view=v-2&v=3");
  expect(placeIn("/pages/teas/green", new URLSearchParams())).toBe("teas/green");
  expect(placeIn("/pages", new URLSearchParams())).toBeNull();
  expect(placeIn("/pages/", new URLSearchParams())).toBeNull();
});

test("an address of before leads to the one of now, with all that it says", () => {
  const now = (search: string, hash = "") => newAddress("/pages", new URLSearchParams(search), hash);
  expect(now("in=teas%2Fgreen")).toBe("/pages/teas/green");
  expect(now("in=teas&view=By+kind&v=2", "#When%20to%20pick")).toBe("/pages/teas?view=By+kind&v=2#When%20to%20pick");
  // It names no key, so it is no way out of this place either.
  expect(now("in=..%2F..%2Fw%2Fteas")).toBe("/pages/..%2F..%2Fw%2Fteas");
  expect(now("in=%2F%2Fevil.example")).toBe("/pages/%2F%2Fevil.example");
  expect(now("find=mild")).toBeUndefined();
  expect(now("in=")).toBeUndefined();
  expect(newAddress("/pages/teas", new URLSearchParams("in=other"), "")).toBeUndefined();
});
