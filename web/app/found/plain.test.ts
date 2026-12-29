import { expect, test } from "vitest";

import { plain } from "./plain.ts";

/// Scenario: web-frame: Found lines without signs
test("a line of a page is read without the signs of its form", () => {
  expect(plain("Weather.** Frost until March")).toBe("Weather. Frost until March");
  expect(plain("## The *late* bed")).toBe("The late bed");
  expect(plain("- [ ] Weigh the `peas`")).toBe("Weigh the peas");
  expect(plain("> See [the plan](trials/plan) and ~~old~~")).toBe("See the plan and old");
  // What is no sign of a form stays.
  expect(plain("seed_lot 3 * 4 = 12")).toBe("seed_lot 3 * 4 = 12");
});
