import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { type Going, GoingContext } from "../using.tsx";
import { emptyBy, isWayOnly, NoPage } from "./empty.tsx";

const PLACE = "shop/price";
const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;

// Whoever may write gets an empty page only where this says "free".
test("a place is free only if the server says that nothing is stored there", () => {
  expect(emptyBy(undefined)).toBe("unknown");
  expect(emptyBy({ records: [null] })).toBe("free");
  expect(emptyBy({ records: [{ key: PLACE, version: 1 }] })).toBe("taken");
});

test("a place with a single fact leads to it", () => {
  const html = renderToStaticMarkup(<GoingContext value={going}><NoPage place={PLACE} empty="taken" why={undefined} /></GoingContext>);
  expect(html).toContain(`href="/w/${PLACE}"`);
  expect(html).toContain("Open what stands here");
  expect(html).not.toContain("There is no page here.");
});

test("nobody hears that there is no page before that is known", () => {
  expect(renderToStaticMarkup(<NoPage place={PLACE} empty="unknown" why={undefined} />)).not.toContain("There is no page here.");
  expect(renderToStaticMarkup(<NoPage place={PLACE} empty="free" why={undefined} />)).toContain("There is no page here.");
});

test("a file opens at once, and nobody stops at a page that only leads to it", () => {
  const file = { page: { opens: false }, below: 0 };
  expect(isWayOnly(file, undefined)).toBe(true);
  expect(isWayOnly({ page: { opens: true }, below: 0 }, undefined)).toBe(false);
  expect(isWayOnly({ page: null, below: 0 }, undefined)).toBe(false);
  // Pages that lie in it stand on this page and on no other.
  expect(isWayOnly({ ...file, below: 2 }, undefined)).toBe(false);
  expect(isWayOnly(file, 3), "somebody asked for this version").toBe(false);
});
