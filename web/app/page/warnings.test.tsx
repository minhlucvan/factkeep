import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Reviewed } from "../../client/shapes.ts";
import { Warnings } from "./warnings.tsx";

test("what nobody could search stands beside the yes, and in no box on top of the page", () => {
  const review = { moved: [], weak: [], cannot_read: [], cannot_read_total: 0, ignored: 0, unseen: ["quote.pdf"] } as unknown as Reviewed;
  expect(renderToStaticMarkup(<Warnings review={review} />)).toBe("");
});
