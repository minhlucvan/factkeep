import { expect, test } from "vitest";

import type { Page } from "../../client/shapes.ts";
import { isBlank, leftOver } from "./left-empty.ts";

const at = "2026-12-30T08:00:00Z";
const page = (more: object = {}, words?: string, task = 1) => ({ key: "untitled", version: 1, newest: 1, title: "Untitled", trashed: false, doc: { type: "doc", content: words === undefined ? [] : [{ type: "paragraph", content: [{ type: "text", text: words }] }] }, work: { writing: true, task: { key: "sys/tasks/a/job", version: task, changed_at: at } }, ...more }) as unknown as Page;

test("a page without a title and a text is blank", () => {
  expect(isBlank(page())).toBe(true);
  expect(isBlank(page({ title: "Letter" }))).toBe(false);
  expect(isBlank(page({}, "Write to them."))).toBe(false);
  expect(isBlank(page({ doc: undefined })), "nobody knows its text").toBe(false);
});

/// Scenario: work-pages: Left without a word
test("only what this person began and left as it was goes away again", () => {
  const begun = { key: "sys/tasks/a/job", version: 1 };
  expect(leftOver(undefined, page(), true), "a page that was there").toBeUndefined();
  expect(leftOver(begun, page(), true)).toEqual({ task: begun, page: { key: "untitled", version: 1 } });
  for (const [why, one, isSaved] of [
    ["words that are not saved yet", page(), false],
    ["a title", page({ title: "Letter" }), true],
    ["a text", page({}, "Write to them."), true],
    ["a day, a person or a page was chosen", page({}, undefined, 2), true],
    ["it is in the trash already", page({ trashed: true }), true],
    ["it was handed over", page({ work: { writing: false, task: { key: "sys/tasks/a/job", version: 1 } } }), true],
  ] as const)
    expect(leftOver(begun, one, isSaved), why).toBeUndefined();
});
