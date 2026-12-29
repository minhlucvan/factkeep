import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Reviewed } from "../../client/shapes.ts";
import { Warnings } from "./warnings.tsx";

const words = (unseen?: string[]) => {
  const review = { moved: [], weak: [], cannot_read: [], cannot_read_total: 0, ignored: 0, ...(unseen && { unseen }) } as unknown as Reviewed;
  return renderToStaticMarkup(<Warnings review={review} />).replaceAll(/<[^>]+>/g, "");
};

test("one line names the files that nobody can look into", () => {
  expect(words()).toBe("");
  expect(words([])).toBe("");
  expect(words([""])).toBe("Nobody can look for passwords in this file, or not in all of it. Open it yourself before you say yes.");
  expect(words(["a.pdf", "b.xlsm"])).toContain("in a.pdf, b.xlsm, or not in all of it.");
  expect(words(["1.pdf", "2.pdf", "3.pdf", "4.pdf", "5.pdf"])).toContain("in 1.pdf, 2.pdf, 3.pdf and 2 more files, or");
});
