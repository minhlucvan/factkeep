import { expect, test } from "vitest";

import { inOneLine } from "./apart.tsx";

test("plain words are one piece, and words that go the other way stand apart", () => {
  expect(inOneLine(["Ana changed ", { own: "Milk" }, "."])).toEqual(["Ana changed Milk."]);
  const pieces = inOneLine(["Ana changed ", { own: "חלב" }, " twice"]);
  expect([pieces.length, pieces[0], pieces[2]]).toEqual([3, "Ana changed ", " twice"]);
});
