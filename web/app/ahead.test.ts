import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { questionsAhead, Resting } from "./ahead.ts";
import { belowOf, pageOf, placesIn } from "./questions.ts";

const AT = "https://facts.example.com";

/// Scenario: desktop-app: A page is asked for before the click
test("a link to a page asks for what that page needs first", () => {
  const all = [placesIn("teas"), pageOf("teas/green"), belowOf("teas/green")];
  expect(questionsAhead(`${AT}/pages/teas/green`, AT, "")).toEqual(all);
  expect(questionsAhead(`${AT}/s/tea/pages/teas/green#part`, AT, "/s/tea")).toEqual(all);
});

test("nothing is asked for another space, another site, an old version or what is no page", () => {
  for (const to of [`${AT}/s/milk/pages/teas/green`, "https://evil.example/s/tea/pages/teas/green", `${AT}/s/tea/pages/teas/green?v=2`, `${AT}/s/tea/today`, `${AT}/s/tea/pages`, "mailto:ana@example.com", ""]) {
    expect(questionsAhead(to, AT, "/s/tea"), to).toEqual([]);
  }
});

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

test("only a link on which somebody rests is asked for, and each one once", () => {
  const asked: string[] = [];
  const resting = new Resting((to) => asked.push(to));
  resting.on("a");
  vi.advanceTimersByTime(30);
  resting.on("b");
  vi.advanceTimersByTime(30);
  resting.on("b");
  vi.advanceTimersByTime(40);
  expect(asked).toEqual(["b"]);
  resting.on(undefined);
  resting.on("c");
  resting.on(undefined);
  vi.advanceTimersByTime(500);
  expect(asked).toEqual(["b"]);
});
