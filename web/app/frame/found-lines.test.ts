import { expect, test } from "vitest";

import { liesIn } from "./found-lines.tsx";

// Scenario: web-pages: A page is found while someone types
test("a page that was found says only what lies right above it", () => {
  expect(liesIn("website/news/thirteen", { "website/news": "News", website: "Website" })).toBe("News");
  expect(liesIn("website/news/thirteen"), "until the name is known").toBe("News");
  expect([liesIn("agents/writer"), liesIn("people/ana")]).toEqual(["People and agents", "People and agents"]);
  expect(liesIn("website")).toBeUndefined();
});
