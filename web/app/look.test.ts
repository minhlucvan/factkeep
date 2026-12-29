import { expect, test } from "vitest";

import { otherColours } from "./look.ts";

test("the press goes to the other one of light and dark than what is seen", () => {
  expect([otherColours("system", true), otherColours("system", false), otherColours("dark", false), otherColours("light", true)]).toEqual(["light", "dark", "light", "dark"]);
});
