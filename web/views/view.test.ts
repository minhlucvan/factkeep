import { expect, test } from "vitest";

import cases from "./cases.json";
import { gone, problem, without, type Condition, type Property, type View } from "./view.ts";

const properties = cases.properties as Property[];

/// Scenario: web-client: A view asks for something that is gone
test.each(cases.views)("$what", ({ view, gone: wanted, ...more }) => {
  const found = gone(view as View, properties);
  expect(found).toEqual(wanted);
  expect(without(view as View, found)).toEqual("without" in more && more.without ? more.without : view);
});

test("a question has its limits, and the message names them", () => {
  const one: Condition = { property: "p-stock", test: "filled" };
  const deep = (levels: number): Condition => (levels ? { any: [deep(levels - 1)] } : one);
  const many = (count: number): Condition => ({ all: Array.from({ length: count }, () => one) });
  for (const good of [one, many(50), deep(4), { not: deep(3) }]) expect(problem(good)).toBeUndefined();
  expect(problem({ all: [many(25), many(26)] })).toContain("51 conditions, and at most 50");
  expect(problem({ not: deep(4) })).toContain("5 levels");
  expect(problem({ all: [one, { not: { any: [] } }] })).toContain("no condition");
});
