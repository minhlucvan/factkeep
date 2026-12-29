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
