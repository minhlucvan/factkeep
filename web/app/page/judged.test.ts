import { expect, test } from "vitest";

import { isResult } from "./judged.tsx";

/// Scenario: web-pages: A result has no yes of its own
test("a result that is still with its work gets its yes there and nowhere else", () => {
  expect(["sys/drafts/2026-a/step-3/1", "sys/drafts/2026-a/step-2-photo/1"].map(isResult)).toEqual([true, true]);
  // The draft of a task of its own has no signature, so its page still asks.
  expect(["sys/drafts/buy/1", "website/news/thirteen"].map(isResult)).toEqual([false, false]);
});
