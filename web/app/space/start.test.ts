import { expect, test } from "vitest";

import { filled } from "./start.ts";

/** Scenario: web-frame: The page that a code leads to */
test("the text names this space, and no place is left open", () => {
  const text = 'Run `factkeep login {server}`, then `factkeep login --as {agent}` and `factkeep start task "{task}"`.';
  expect(filled(text, "http://127.0.0.1:4600/s/tea")).toBe('Run `factkeep login http://127.0.0.1:4600/s/tea`, then `factkeep login --as agents/helper` and `factkeep start task "WHAT YOU WANT DONE"`.');
  // What stands in the address is not filled again.
  expect(filled("{server}", "http://x/{task}")).toBe("http://x/{task}");
});
