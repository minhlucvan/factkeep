import { expect, test } from "vitest";

import { fromAddress, toAddress, type Query } from "./address.ts";
import { LAYOUTS, TESTS, type Condition, type View } from "./view.ts";

const all: View = { id: "v-1", name: "All", layout: "table" };
const open: View = { id: "v-2", name: "Open", layout: "board", by: "p-kind", only: { property: "p-1", test: "filled" }, sort: [{ down: true }], hide: ["p-9"] };
const views = [all, open];

/** As it goes through the bar of a browser. */
const sent = (query: Query): Query => [...new URLSearchParams(new URLSearchParams(query.map((one) => [...one])).toString())];

/// Scenario: web-client: A person shares what they see
test("the other person sees the same condition and order", () => {
  const shown: View = { ...open, only: { any: [{ property: "p-1", test: "has", value: "50 % & more" }] }, sort: [{ property: "field:Left, now" }] };
  const query = sent(toAddress(open, shown));
  expect(query.map(([name]) => name)).toEqual(["view", "only", "sort"]);
  expect(fromAddress(query, views)).toEqual({ view: shown, isChanged: true });
});

test("a view as it is saved needs only its id, and none is the first one", () => {
  expect(toAddress(open, open)).toEqual([["view", "v-2"]]);
  expect(fromAddress([["view", "v-2"]], views)).toEqual({ view: open, isChanged: false });
  expect(fromAddress([["p", "2"]], views)).toEqual({ view: all, isChanged: false });
});

test("what a person took away stays away", () => {
  const { by: _by, only: _only, ...rest } = open;
  const shown: View = { ...rest, sort: [], hide: [] };
  expect(fromAddress(sent(toAddress(open, shown)), views)).toEqual({ view: shown, isChanged: true });
});

test("any view comes back as it was, in 10,000 of them", () => {
  let seed = 1;
  const below = (most: number) => (seed = (seed * 48_271) % 2_147_483_647) % most;
  const pick = <One>(from: readonly One[]): One => from[below(from.length)]!;
  const words = () => pick(["p-1", "field:a b", "ü:&=#+%", '"\\', "down:up", "\n", "名"]);
  const condition = (depth: number): Condition => {
    const some = () => Array.from({ length: 1 + below(3) }, () => condition(depth - 1));
    const what = depth ? below(4) : 3;
    if (what === 0) return { all: some() };
    if (what === 1) return { any: some() };
    if (what === 2) return { not: condition(depth - 1) };
    return { property: words(), test: pick(TESTS), ...(below(2) && { value: words() }), ...(below(3) === 0 && { choice: words() }) };
  };
  const list = () => Array.from({ length: below(3) }, words);
  for (let turn = 0; turn < 10_000; turn++) {
    const sort = Array.from({ length: below(3) }, () => ({ ...(below(3) && { property: words() }), ...(below(2) && { down: true }) }));
    const shown: View = { id: "v-2", name: "Open", layout: pick(LAYOUTS), sort, hide: list(), order: list(), ...(below(2) && { by: words() }), ...(below(3) && { only: condition(3) }) };
    const read = fromAddress(sent(toAddress(open, shown)), views);
    expect("view" in read && { order: [], ...read.view }, `${turn}`).toEqual(shown);
  }
});

test("an address that nobody can read is said, and never shown as another view", () => {
  const deep = `${'{"not":'.repeat(30)}{"property":"a","test":"filled"}${"}".repeat(30)}`;
  const bad: Query[] = [
    [["layout", "cube"]],
    [["sort", "sideways:p-1"]],
    ...["{", "null", "[]", "1", '{"all":1}', '{"all":[{"property":"a"}]}', '{"property":"a","test":"like"}', '{"property":1,"test":"is"}', '{"property":"a","test":"is","value":2}', '{"property":"a","test":"is","more":""}', '{"all":[],"any":[]}', '{"__proto__":{"all":[]}}', deep].map((only): Query => [["only", only]]),
  ];
  for (const query of bad) expect(fromAddress(query, views), JSON.stringify(query)).toEqual({ problem: expect.stringContaining("cannot be read") });
  expect(fromAddress([["view", "v-9"]], views)).toEqual({ problem: expect.stringContaining("no longer there") });
  const many = JSON.stringify({ all: Array.from({ length: 51 }, () => ({ property: "a", test: "filled" })) });
  expect(fromAddress([["only", many]], views)).toEqual({ problem: expect.stringContaining("at most 50") });
});
