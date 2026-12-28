import { expect, test } from "vitest";

import type { Made } from "./says.ts";
import { changesIn, placedBy, type Seen } from "./signing.ts";

const one = (name: string, version = 1, place?: string): Made => ({ what: { key: `sys/drafts/x/${name}`, version }, title: name, is_draft: true, ...(place && { place }) });
const seen: Seen[] = [one("all"), one("news", 1, "news/14")];

test("what was shown can be signed as long as nothing of it changed", () => {
  expect(changesIn(seen, [one("all"), one("news", 1, "news/14")], 5)).toEqual({ changes: [], isComing: false });
});

test("a newer version, another place, a new result and one that is gone each stop the yes, and say why", () => {
  const did = (newest: Made[]) => changesIn(seen, newest, 5).changes.map(({ title, did }) => [title, did]);
  expect(did([one("all", 2), one("news", 1, "news/14")])).toEqual([["all", "has a newer version"]]);
  expect(did([one("all"), one("news", 1, "shop/14")])).toEqual([["news", "goes to another place now"]]);
  expect(did([one("all"), one("news")])).toEqual([["news", "stays with this work now"]]);
  expect(did([one("all"), one("news", 1, "news/14"), one("more")])).toEqual([["more", "is new here"]]);
  expect(did([one("all")])).toEqual([["news", "is no longer part of this yes"]]);
  expect(did([one("all", 2), one("news", 1, "shop/14")])).toHaveLength(2);
});

test("the own choice of a place counts as read, and nobody can sign before it is here", () => {
  const mine = placedBy(seen, { result: "sys/drafts/x/all", saw: 1, place: "news/all" }, 7);
  // The page still has the answer of before.
  expect(changesIn(mine, seen, 6)).toEqual({ changes: [], isComing: true });
  expect(changesIn(mine, [one("all", 1, "news/all"), seen[1]!], 7)).toEqual({ changes: [], isComing: false });
  // Somebody else was faster, also if they put it back to where it was.
  expect(changesIn(mine, seen, 8).changes).toHaveLength(1);
  // A choice for a version that is not on the screen is no reading of it.
  expect(placedBy(seen, { result: "sys/drafts/x/all", saw: 2 }, 7)).toEqual(seen);
});
