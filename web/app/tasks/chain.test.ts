import { expect, test } from "vitest";

import { drawn, SIZE } from "./chain.ts";

const at = (keys: string[], arrows: [string, string][]) => {
  const found = drawn(keys, arrows.map(([from, to]) => ({ from, to })));
  const { boxes } = found;
  return { ...found, place: (key: string) => boxes.get(key) ?? { x: NaN, y: NaN } };
};

test("each task stands one step after the last one that it follows", () => {
  const { place, width, height } = at(["a", "b", "c", "d"], [["a", "b"], ["a", "c"], ["b", "d"], ["c", "d"], ["a", "d"]]);
  expect(place("b").x).toBe(place("c").x);
  expect(place("a").x).toBeLessThan(place("b").x);
  expect(place("d").x).toBeGreaterThan(place("b").x);
  expect(place("c").y - place("b").y).toBeGreaterThanOrEqual(SIZE.tall);
  // One that is alone in its step stands in the middle of the others.
  expect(place("a").y).toBe((place("b").y + place("c").y) / 2);
  expect([width, height].every((size) => size > SIZE.tall)).toBe(true);
});

test("a circle ends, and an arrow to a task that is not there is none", () => {
  expect(at(["a", "b"], [["a", "b"], ["b", "a"]]).boxes.size).toBe(2);
  expect(at(["a"], [["a", "gone"]]).lines).toEqual([]);
  expect(at(["a", "b"], [["a", "b"]]).lines).toHaveLength(1);
});
