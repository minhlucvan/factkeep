import { expect, test } from "vitest";

import type { Doc, Page } from "../../client/shapes.ts";
import { movesText } from "./still.ts";

const doc = (text: string): Doc => ({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text }] }] });
const page = (more: Partial<Page> = {}) => ({ key: "teas/green", version: 1, title: "Green tea", trashed: false, doc: doc("Mild"), frame: {}, ...more }) as Page;

test("only another text waits for the person who reads", () => {
  expect(movesText(page(), page())).toBeUndefined();
  expect(movesText(page(), page({ frame: { font: "mono" } }))).toBeUndefined();
  expect(movesText(page(), page({ version: 2, newest: 2, doc: doc("Strong") }))).toBe("There is a newer version.");
  expect(movesText(page(), page({ doc: doc("Milder") })), "a value of another page").toBe("Something that this page rests on changed.");
});

test("whoever wrote here a moment ago has the page as it is now", () => {
  const wrote = page({ writes: true });
  const locked = page({ writes: true, version: 2, doc: doc("Mild. Good."), frame: { locked: true } });
  expect(movesText(wrote, locked)).toBeUndefined();
  expect(movesText(locked, page({ ...locked, version: 3 }))).toBe("There is a newer version.");
});

test("a page in the trash and another page are shown at once", () => {
  expect(movesText(page(), page({ version: 2, trashed: true }))).toBeUndefined();
  expect(movesText(page(), page({ key: "teas/black", doc: doc("Strong") }))).toBeUndefined();
});
