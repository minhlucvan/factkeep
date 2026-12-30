import { expect, test } from "vitest";

import { isBlank } from "./blank.ts";

const page = (title: string, words?: string) => ({ title, doc: { type: "doc", content: words === undefined ? [] : [{ type: "paragraph", content: [{ type: "text", text: words }] }] } });

test("a page without a title and a text is blank", () => {
  expect(isBlank(page("Untitled"))).toBe(true);
  expect(isBlank(page("Letter"))).toBe(false);
  expect(isBlank(page("Untitled", "Write to them."))).toBe(false);
  expect(isBlank({ title: "Untitled" } as never), "nobody knows its text").toBe(false);
});
