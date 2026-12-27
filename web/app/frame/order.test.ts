import { expect, test } from "vitest";

import { placed, step, toOther, wayBack } from "./order.ts";

const page = (key: string) => ({ key, page: { id: `id-${key}` } });
const all = [page("buying"), page("money"), { key: "old", page: null }, page("shop")];

test("a page goes one step up or down, and not further than the list", () => {
  expect(step(all, "money", -1, true)).toEqual({ after: null });
  expect(step(all, "buying", 1, true)).toEqual({ after: "id-money" });
  expect(step(all, "buying", -1, true)).toBeUndefined();
  expect(step(all, "shop", 1, true)).toBeUndefined();
  expect(step(all, "money", -1, false), "what stands before it is not known").toBeUndefined();
});

test("a folder without a page does not move, and nothing goes right after it", () => {
  expect(step(all, "old", -1, true)).toBeUndefined();
  expect(step(all, "money", 1, true)).toBeUndefined();
  expect(step(all, "shop", -1, true), "above the folder").toEqual({ after: "id-money" });
});

test("a page that is let go where it stands stays", () => {
  expect(toOther(all, "money", "money", true, true)).toBeUndefined();
  expect(toOther(all, "money", "buying", true, true)).toBeUndefined();
  expect(toOther(all, "money", "old", false, true)).toBeUndefined();
  expect(toOther(all, "shop", "buying", false, true)).toEqual({ after: null });
  expect(toOther(all, "shop", "buying", true, true)).toEqual({ after: "id-buying" });
});

test("the order after it, and the way back", () => {
  expect(placed(all, "shop", { after: null })).toEqual(["shop", "buying", "money", "old"]);
  expect(placed(all, "buying", { after: "id-money" })).toEqual(["money", "buying", "old", "shop"]);
  expect(wayBack(all, "money", true)).toEqual({ after: "id-buying" });
  expect(wayBack(all, "buying", true)).toEqual({ after: null });
  expect(wayBack(all, "shop", true), "it stood after a folder without a page").toBeUndefined();
});
