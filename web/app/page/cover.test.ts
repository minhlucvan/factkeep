import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Face } from "../../client/shapes.ts";
import { COVERS, CoverPicture } from "../../design/covers.tsx";
import { coverOf, imageOf, NONE, withCover, withPicture } from "../cover.ts";

test("another cover leaves the sign and the colour alone", () => {
  const look: Face = { icon: "cup", color: "yellow", cover: "sea" };
  expect(withCover(look, "dots")).toEqual({ icon: "cup", color: "yellow", cover: "dots" });
  expect(withCover(look, NONE)).toEqual({ icon: "cup", color: "yellow" });
  expect(withCover({}, "shelf")).toEqual({ cover: "shelf" });
});

/// Scenario: own-covers: A person chooses their picture
test("an own picture and a cover take each other's place", () => {
  const own = withPicture({ icon: "cup", cover: "sea" }, "pictures/field");
  expect(own).toEqual({ icon: "cup", picture: "pictures/field" });
  expect(withPicture(own as Face, "pictures/field")).toBeUndefined();
  expect(withCover(own as Face, "dots")).toEqual({ icon: "cup", cover: "dots" });
  expect(withCover(own as Face, NONE)).toEqual({ icon: "cup" });
  expect(imageOf("pictures/a b")).toBe("/v1/page/content?key=pictures%2Fa+b");
});

test("what changes nothing is not sent", () => {
  expect([withCover({ cover: "sea" }, "sea"), withCover({ icon: "cup" }, NONE), withCover({}, "constructor")]).toEqual([undefined, undefined, undefined]);
});

test("a cover that this app cannot draw is not drawn", () => {
  expect([coverOf({ cover: "sea" }), coverOf({ cover: "moon" } as unknown as Face), coverOf({}), coverOf(undefined)]).toEqual(["sea", undefined, undefined, undefined]);
});

test("a picture says what it shows, and in a menu its name does", () => {
  for (const name of COVERS) {
    const large = renderToStaticMarkup(createElement(CoverPicture, { name }));
    const small = renderToStaticMarkup(createElement(CoverPicture, { name, isSmall: true }));
    expect([/role="img" aria-label="[^"]+"/.test(large), small.includes("aria-hidden") && !small.includes("role=")]).toEqual([true, true]);
  }
});
