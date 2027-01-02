import { expect, test } from "vitest";

import { addressOf, agentIn, hereOf, isApart, kindRows, wayTo } from "./places.tsx";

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

/// Scenario: web-frame: Kinds stand in Company
test("each kind stands below Kinds with its own sign, and those of Factkeep keep their name", () => {
  expect([wayTo("types"), at("/kinds"), at("/pages/types/variety"), isApart("types")]).toEqual(["/kinds", "types", "types/variety", true]);
  const kinds = [
    { key: "types/decision", name: "Decision", icon: "bulb", color: "yellow", from: "factkeep" as const, pages: 4 },
    { key: "types/variety", name: "Variety", icon: "leaf", color: "green", from: { made: { person: "ana" } }, pages: 12 },
  ];
  expect(kindRows(kinds)).toEqual([
    { key: "types/decision", name: "Decision", look: { sign: "bulb", tone: "yellow" }, isFixed: true },
    { key: "types/variety", name: "Variety", look: { sign: "leaf", tone: "green" }, isFixed: false },
  ]);
});

test("a file is marked at the side while it is open, and nothing that lies outside the pages is", () => {
  const at = (path: string) => hereOf({ path, query: new URLSearchParams() });
  expect(at("/w/fairs/spring/price-list-pdf")).toBe("fairs/spring/price-list-pdf");
  expect(at("/w/agents/penna")).toBeNull();
  expect(at("/w/sys/drafts/9/letter")).toBeNull();
});

/// Scenario: agents-as-pages: A person opens a page of an agent
test("a page of an agent belongs to that agent, and the way at the top leads back to it", () => {
  expect(agentIn("/pages/agents/keeper/notes/may", "agents/keeper/notes/may")).toBe("agents/keeper");
  expect(agentIn("/agents/keeper", null)).toBe("agents/keeper");
  expect([agentIn("/people", null), agentIn("/pages/shop", "shop")]).toEqual([undefined, undefined]);
  expect(["agents", "agents/keeper", "agents/keeper/notes", "shop"].map(wayTo)).toEqual(["/people", "/agents/keeper", "/pages/agents/keeper/notes", "/pages/shop"]);
});
