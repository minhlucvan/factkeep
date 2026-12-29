import { expect, test } from "vitest";

import { besideIt, middle, type Point } from "./camera.ts";

/// Scenario: web-graph: Opening the graph
test("a trace that is wider than the room leaves none of it empty, and its middle stays in sight", () => {
  const room = { left: 14, top: 22, width: 460, height: 400 };
  const seen = (xs: number[]) => {
    const points = xs.map((x): Point => [x, 0]);
    const { x, scale } = besideIt(middle([0, 0], room, 1), points, room, 100);
    return { left: Math.min(...xs) * scale - 100 + x, right: Math.max(...xs) * scale + 100 + x, chosen: x };
  };
  // Nothing stands on its left, so it goes to the left, and what follows has the room.
  expect(seen([0, 285, 570])).toEqual({ left: 14, right: 784, chosen: 114 });
  expect(seen([-570, -285, 0])).toEqual({ left: -296, right: 474, chosen: 374 });
  // With cards on both sides it stays in the middle.
  expect(seen([-285, 0, 285]).chosen).toBe(244);
});
