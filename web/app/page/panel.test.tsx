import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Doc, Graph, GraphThing } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { around, headingsIn, Net, placesAround, Ties } from "./panel.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const thing = (key: string, title: string, more: Partial<GraphThing> = {}): GraphThing => ({ key, title, kind: "page", place: key.split("/")[0]!, ...more });
const graph: Graph = {
  things: [thing("people/ana", "Ana", { kind: "person" }), thing("suppliers/hill", "Hill Farm"), thing("teas/zhu", "Zhu"), thing("weeks/48", "Week 48"), thing("tests/3", "The test of 3 Feb"), thing("teas/zhu/lots", "Lots")],
  lines: [
    { from: 2, to: 0, kind: "made" },
    { from: 2, to: 1, kind: "links" },
    { from: 2, to: 1, kind: "links" },
    { from: 3, to: 2, kind: "links" },
    { from: 2, to: 4, kind: "rests" },
    { from: 5, to: 1, kind: "links" },
  ],
  total: 6,
  complete: true,
  upto: 7,
};
const drawn = (it: ReactNode) => renderToStaticMarkup(<GoingContext value={going}>{it}</GoingContext>);
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").trim();

// Scenario: web-pages: The panel shows the headings of a page
test("the contents are the headings of the text, also those in a part that is folded", () => {
  const heading = (words: string, level: number): Doc => ({ type: "heading", attrs: { level }, content: [{ type: "text", text: words }] });
  const parts = [heading("Sowing", 2), { type: "paragraph", content: [{ type: "text", text: "In May." }] }, { type: "toggle", content: [heading("Notes", 3)] }, heading("Sowing", 2), heading(" ", 2)] as Doc[];
  expect(headingsIn(parts)).toEqual([
    { words: "Sowing", level: 2, nth: 0 },
    { words: "Notes", level: 3, nth: 0 },
    { words: "Sowing", level: 2, nth: 1 },
  ]);
});

// Scenario: web-pages: The panel shows what is tied to a page
test("the links of a page go out, come in, and rest on something, each once and none of its neighbours", () => {
  const { to, back, on } = around(graph, "teas/zhu");
  expect([to, back, on].map((all) => all.map(({ title }) => title))).toEqual([["Hill Farm"], ["Week 48"], ["The test of 3 Feb"]]);
  const html = drawn(<Ties graph={graph} place="teas/zhu" title="Zhu" above={{ key: "teas", name: "Teas" }} />);
  expect(plain(html)).toMatch(/This page links to Hill Farm Pages that link here Week 48 Rests on The test of 3 Feb$/);
  expect(html).toContain('href="/pages/suppliers/hill"');
});

test("a page that only a property names is a link too, once and not the page itself", () => {
  const written = { "[[Hill]]": { to: "suppliers/hill", title: "Hill Farm", opens: true, heading: null }, "[[Fen]]": { to: "suppliers/fen", title: "Fen Bulbs", opens: true, heading: null }, "[[Zhu]]": { to: "teas/zhu", title: "Zhu", opens: true, heading: null }, "[[Gone]]": { to: null, many: 0 } };
  expect(around(graph, "teas/zhu", written).to.map(({ title }) => title)).toEqual(["Hill Farm", "Fen Bulbs"]);
});

test("a page that nothing is tied to says so, and draws nothing", () => {
  const html = drawn(<Ties graph={{ ...graph, lines: [] }} place="teas/zhu" title="Zhu" above={undefined} />);
  expect(plain(html)).toBe("This page links to Nothing yet Pages that link here Nothing yet Rests on Nothing");
  expect(html).not.toContain("<svg id");
});

test("the small graph has the page in the middle and no two others on one spot", () => {
  const spots = placesAround(6);
  expect(new Set(spots.map(({ x, y }) => `${x} ${y}`)).size).toBe(6);
  // The name below the middle needs its room.
  for (const { x, y } of spots) expect(Math.abs(y - 96) > 30, `${x} ${y}`).toBe(true);
  for (const { x, y } of spots) expect(x > 20 && x < 280 && y > 10 && y < 190, `${x} ${y}`).toBe(true);
  const html = drawn(<Net title="Zhu" of="teas/zhu" others={[{ key: "suppliers/hill", title: "Hill Farm with a very long name", look: { sign: "doc", tone: "orange" } }]} />);
  expect(html).toContain('aria-hidden="true"');
  expect(html).toContain("Hill Farm with a…");
});
