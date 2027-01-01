import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Reviewed } from "../../client/shapes.ts";
import { Comments } from "./comments.tsx";

const drawn = (comments: object[], decides = true) => renderToStaticMarkup(<Comments review={{ comments, comments_hidden: 0 } as unknown as Reviewed} me="people/ana" decides={decides} onSettle={() => Promise.resolve(true)} />);
const comment = { key: "sys/reviews/a", open: true, words: "The price is of last year", by: "people/ben", yours: true, recorded_at: "2026-12-28T09:00:00Z" };

test("what was said about a stored thing stands on its page, and who decides can settle it", () => {
  expect(drawn([comment])).toContain("The price is of last year");
  expect(drawn([comment])).toContain("Settle");
  expect(drawn([comment], false)).not.toContain("Settle");
  expect(drawn([])).toBe("");
});

test("a comment on a canvas element names it and keeps its old words when it is removed", () => {
  const anchored = { ...comment, at: { element: "s1" }, then: "Who is it for?", lost: false };
  const at = drawn([anchored]);
  expect(at).toContain("Part s1: Who is it for?");
  expect(at).not.toContain("no longer on the canvas");
  const gone = drawn([{ ...anchored, lost: true, now: null }]);
  expect(gone).toContain("Part s1: Who is it for?");
  expect(gone).toContain("no longer on the canvas");
});
