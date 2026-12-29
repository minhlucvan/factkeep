import { expect, test } from "vitest";

import { addressOf, hereOf, isApart, wayTo } from "./places.tsx";

const at = (address: string) => {
  const { pathname: path, searchParams: query } = new URL(address, "http://127.0.0.1");
  return hereOf({ path, query });
};

/// Scenario: web-frame: Policies and mandates are two places
test("policies and mandates each have a page of their own, and the row at the side knows it", () => {
  expect([wayTo("policies"), wayTo("mandates")].map(at)).toEqual(["policies", "mandates"]);
  expect(at("/trust?new")).toBe("mandates");
  expect(at("/trust/prices/tea")).toBe("mandates/prices/tea");
  expect(at("/trust/shop/mandates/tea-prices")).toBe("shop/mandates/tea-prices");
  expect(at("/pages/shop/spring")).toBe("shop/spring");
  expect(at("/today")).toBeNull();
});

test("what has a place of its own at the side is no page of the space", () => {
  expect(["handbook", "policies", "mandates", "agents", "shop"].filter(isApart)).toEqual(["handbook", "policies", "mandates", "agents"]);
  expect(addressOf("mandates/tea-prices", { opens: false })).toBe("/trust/tea-prices");
});
