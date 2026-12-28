import { expect, test } from "vitest";

import { placeFor } from "./new-page.tsx";

test("a new page lies in the place that is read, and not in one that has its own way to grow", () => {
  expect(placeFor("shop/prices/coffee")).toBe("shop");
  expect(["handbook/release", "skills/reading", "policies/refunds", "agents/planner", "sys/runs/a", null].map(placeFor)).toEqual(["", "", "", "", "", ""]);
});
