import { expect, test } from "vitest";

import { isItsPage, placeAddress, shownAt, skillAddress } from "./places.ts";

const at = (query: string) => shownAt(new URLSearchParams(query));

/// Scenario: agents-as-pages: An address of before
test("an address of 0.3.0 leads to where that stands now", () => {
  expect(["space", "drafts", "skills", "knowledge", "starts", "rights"].map((one) => at(`at=${one}`))).toEqual(["overview", "tasks", "handbook", "learned", "settings", "settings"]);
  expect(at("at=skills&skill=count")).toBe("skill");
  expect(["", "at=nothing", "at=toString", "at=overview"].map(at)).toEqual(Array(4).fill("overview"));
});

test("each part has its own address, and the overview that of the agent", () => {
  expect(placeAddress("agents/keeper", "overview")).toBe("/agents/keeper");
  expect(placeAddress("agents/keeper", "inbox")).toBe("/agents/keeper?at=inbox");
  const skill = new URL(skillAddress("agents/keeper", "write an offer"), "http://a").searchParams;
  expect([shownAt(skill), skill.get("skill")]).toEqual(["skill", "write an offer"]);
  expect([isItsPage("handbook"), isItsPage("tasks")]).toEqual([true, false]);
});
