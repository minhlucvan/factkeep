import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Dot, DOTS } from "../../design/drawing.tsx";
import { coveredBy, NARROW } from "./covering.ts";
import css from "./graph.css?raw";

const SHEETS = import.meta.glob<string>(["../../design/*.css", "../**/*.css"], { query: "?raw", import: "default", eager: true });

/// Scenario: web-graph: Opening the graph
test("no other part of the app gives the dots a colour", () => {
  const names = DOTS.flatMap((color) => /class="([^"]*)"/.exec(renderToStaticMarkup(<Dot color={color} />))![1]!.split(" "));
  expect(Object.keys(SHEETS).length).toBeGreaterThan(5);
  for (const name of new Set(names)) {
    // The styles of a part stay when a person goes on, so a rule for the same name anywhere would win or lose by chance.
    const sheets = Object.entries(SHEETS).filter(([, sheet]) => new RegExp(`(^|[\\s,}(])\\.${name}(?![\\w-])[^{}]*\\{[^}]*background`, "m").test(sheet) || new RegExp(`^\\.${name}(?![\\w-])[^{}]*\\{[^}]*--dot`, "m").test(sheet));
    expect(sheets.map(([path]) => path), name).toEqual(["../../design/drawing.css"]);
  }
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
