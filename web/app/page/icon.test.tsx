import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Face } from "../../client/shapes.ts";
import { Tile, type Look } from "../../design/tile.tsx";
import { chosenIn, colorId, iconId, lookNow, withChoice } from "../icon.ts";

const RULE: Look = { sign: "folder", tone: "teal" };

test("another sign leaves the colour and the cover alone", () => {
  expect(withChoice({ icon: "cup", color: "red", cover: "sea" }, { sign: "cup", tone: "red" }, iconId("leaf"))).toEqual({ icon: "leaf", color: "red", cover: "sea" });
  // The colour still goes by the rule, so nobody chose one.
  expect(withChoice({}, RULE, iconId("leaf"))).toEqual({ icon: "leaf" });
});

test("what somebody just chose counts until the page has it, and then the page does", () => {
  const chosen = { version: 3, look: { icon: "cup" } };
  expect(lookNow({ version: 2, look: { icon: "leaf" } }, chosen)).toEqual({ icon: "cup" });
  expect(lookNow({ version: 3, look: { icon: "cup", color: "red" } }, chosen)).toEqual({ icon: "cup", color: "red" });
  expect(lookNow({ version: 2, look: { icon: "leaf" } }, undefined)).toEqual({ icon: "leaf" });
});

test("a colour comes with the sign that is seen", () => {
  expect(withChoice({ cover: "sea" }, RULE, colorId("red"))).toEqual({ icon: "folder", color: "red", cover: "sea" });
  expect(withChoice({ icon: "🍅" }, { ...RULE, own: "🍅" }, colorId("red"))).toEqual({ icon: "🍅", color: "red" });
});

test("what changes nothing is not sent", () => {
  const look: Face = { icon: "cup", color: "red" };
  expect([iconId("cup"), colorId("red"), iconId("constructor"), colorId("purple"), "cup"].map((id) => withChoice(look, RULE, id))).toEqual([undefined, undefined, undefined, undefined, undefined]);
});

test("only what somebody chose is marked", () => {
  expect(chosenIn({}, RULE)).toEqual([]);
  // An older word for the same sign.
  expect(chosenIn({ icon: "page", color: "red" }, { sign: "doc", tone: "red" })).toEqual(["icon:doc", "color:red"]);
  expect(chosenIn({ icon: "🍅" }, { ...RULE, own: "🍅" })).toEqual([]);
});

test("the tile is a button only where it can be changed", () => {
  const look: Look = { sign: "cup", tone: "red", own: "🍅" };
  expect(renderToStaticMarkup(<Tile look={look} isLarge />)).toBe('<span class="pic tone-red" aria-hidden="true">🍅</span>');
  expect(renderToStaticMarkup(<Tile look={look} isLarge says="Change the icon" />)).toBe('<button type="button" class="pic tone-red" aria-label="Change the icon"><span aria-hidden="true">🍅</span></button>');
});
