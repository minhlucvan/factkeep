import { expect, test } from "vitest";

import { joined, offer, askable } from "./asking.ts";

test("the open page takes words as long as it is there", () => {
  expect(askable()).toBeUndefined();
  const green = { title: "Green tea", take: () => undefined };
  const black = { title: "Black tea", take: () => undefined };
  const end = offer(green);
  expect(askable()).toBe(green);
  // The next page can come before the last one is gone.
  const endOfBlack = offer(black);
  end();
  expect(askable()).toBe(black);
  endOfBlack();
  expect(askable()).toBeUndefined();
});

test("what stood in the box stays", () => {
  expect(joined("", "Is it mild?")).toBe("Is it mild?");
  expect(joined("half a thought ", "Is it mild?")).toBe("half a thought Is it mild?");
});
