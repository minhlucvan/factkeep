import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import app from "../../design/app.css?raw";
import drawing from "../../design/drawing.css?raw";
import { Dot, DOTS } from "../../design/drawing.tsx";
import frame from "../../design/frame.css?raw";
import more from "../../design/more.css?raw";
import parts from "../../design/parts.css?raw";
import shared from "../../design/shared.css?raw";
import { coveredBy, NARROW } from "./covering.ts";
import css from "./graph.css?raw";

/// Scenario: web-graph: Opening the graph
test("a dot has a name of its own, and its colour comes from there alone", () => {
  // The styles of a page stay when a person goes on to the graph, and they have a `.dot` that is always green.
  for (const color of DOTS) expect(renderToStaticMarkup(<Dot color={color} />)).toContain(`class="drawn-dot dot-${color}"`);
  expect(/^\.drawn-dot \{[^}]*\}/m.exec(drawing)?.[0]).toContain("background: var(--dot);");
  for (const color of DOTS) expect(drawing).toContain(`.dot-${color} { --dot: var(--dot-${color}); }`);
  for (const sheet of [app, frame, more, parts, shared]) expect(sheet).not.toContain("drawn-dot");
  expect(/\.drawn-dot \{[^}]*\}/.exec(css)?.[0]).not.toContain("background");
});

/// Scenario: web-graph: Someone without a mouse or without the picture
test("in a narrow window most of a trace stays in sight beside its panel", () => {
  const free = (width: number, height: number) => {
    const { left, right, below } = coveredBy({ hasBox: false, hasPanel: true, isTrace: true }, width, height);
    return ((width - left - right) * (height - below)) / (width * height);
  };
  for (const [width, height] of [[375, 640], [600, 440], [NARROW, 440], [NARROW + 1, 440], [860, 420]] as const) expect(free(width, height), `${width} x ${height}`).toBeGreaterThan(0.5);
  // The styles say the same sizes.
  expect(css).toContain("max-height: 36%");
  expect(css).toContain("width: min(330px, 34%)");
  // On the map the panel keeps its room.
  expect(coveredBy({ hasBox: true, hasPanel: true, isTrace: false }, 1200, 700)).toEqual({ left: 235, right: 355, below: 44 });
});
