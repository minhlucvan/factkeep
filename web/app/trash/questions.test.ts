import { expect, test } from "vitest";

import { besidesOf, FAVOURITES, touchedBy, TRASH, trashAfter } from "../questions.ts";

test("throwing a page away and bringing it back make the same answers old", () => {
  const touched = touchedBy("teas/green");
  expect(touched).toContain(TRASH);
  expect(touched).toContain(FAVOURITES);
  expect(touched).toContain(besidesOf("teas/green"));
  expect(touched).toContain("/api/page?key=teas%2Fgreen");
  expect(touched).toContain("/api/pages?in=teas&after=");
  expect(touchedBy("tea")).toContain("/api/pages?in=&after=");
});

test("each part of the trash asks the same as the first", () => {
  expect(TRASH).toBe("/v1/trash?limit=50");
  expect(trashAfter()).toBe(TRASH);
  expect(trashAfter("a b")).toBe("/v1/trash?limit=50&cursor=a+b");
});
