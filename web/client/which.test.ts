import { expect, test } from "vitest";

import { idOf, naming } from "./which.ts";

test("the id says which page it is, and without one its address does", () => {
  expect(idOf({ id: "p-1", key: "teas/zhu" })).toBe("p-1");
  expect(idOf({ key: "teas/zhu" })).toBe("teas/zhu");
  expect(naming({ id: "p-1", key: "teas/zhu" })).toEqual({ id: "p-1" });
  expect(naming({ key: "teas/zhu" })).toEqual({ key: "teas/zhu" });
});
