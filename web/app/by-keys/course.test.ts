import { expect, test } from "vitest";

import { COMMANDS } from "../commands.ts";
import { after, COURSE } from "../course.ts";

/// Scenario: keyboard: Someone learns to say yes
test("a step is over only when its own command ran", () => {
  const yes = COURSE.findIndex(({ id }) => id === "yes");
  expect(after(yes, "later")).toBe(yes);
  expect(after(yes, "down")).toBe(yes);
  expect(after(yes, "yes")).toBe(yes + 1);
  expect(after(COURSE.length, "yes")).toBe(COURSE.length);
});

test("each step teaches a command that has a key", () => {
  for (const { id } of COURSE) expect(COMMANDS.find((one) => one.id === id)?.keys?.length, id).toBeGreaterThan(0);
});
