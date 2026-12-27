import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Block, Mark, TextFile } from "../../client/shapes.ts";
import { Reading } from "./index.tsx";

const drawn = (blocks: Block[], more: Partial<TextFile> = {}) => renderToStaticMarkup(<Reading file={{ path: "a.md", show: "text", blocks, ...more }} />).replace(/^<div class="reading">|<\/div>$/g, "");
const item = (text: string, depth: number, marker: string): Block => ({ shape: "item", text, marks: [], depth, marker });
const words = (text: string, ...marks: Mark[]): Block => ({ shape: "paragraph", text, marks });

test("a deeper item stands in the one above it, and so does its second paragraph", () => {
  expect(drawn([item("a", 1, "3."), item("more", 1, ""), item("b", 2, "-"), item("c", 1, "4.")])).toBe(
    '<ol start="3"><li><p>a</p><p>more</p><ul><li><p>b</p></li></ul></li><li><p>c</p></li></ol>',
  );
  // One that begins too deep still is a list, and nothing of it is lost.
  expect(drawn([item("b", 2, "-"), item("c", 1, "-")])).toBe("<ul><li><p>b</p></li><li><p>c</p></li></ul>");
});

test("looks can lie over each other, and no word is lost", () => {
  expect(drawn([words("one two three", [0, 7, "strong"], [4, 13, "em"])])).toBe("<p><strong>one </strong><strong><em>two</em></strong><em> three</em></p>");
});

test("only a safe address is a link", () => {
  for (const bad of ["javascript:alert(1)", "data:text/html,x", " javascript:alert(1)", "//evil.example", "other.md"]) {
    expect(drawn([words("press", [0, 5, "link", bad])]), bad).toBe("<p>press</p>");
  }
  expect(drawn([words("press", [0, 5, "link", "https://shop.example/"])])).toContain('href="https://shop.example/"');
});

test("what the text leaves out is said", () => {
  expect(drawn([words("a")], { left_out: ["pay", "Eve"] })).toContain("not shown above: <bdi>pay Eve</bdi>");
  expect(drawn([], { too_large: true })).toContain("too large");
});

test("a title that the page already has is not said again", () => {
  const title: Block = { shape: "heading", level: 1, text: "Writer", marks: [] };
  const shown = (without: string) => renderToStaticMarkup(<Reading file={{ path: "a.md", show: "text", blocks: [title, words("a")] }} without={without} />);
  expect(shown("writer")).toBe('<div class="reading"><p>a</p></div>');
  expect(shown("planner")).toContain('<h2 class="size-1">Writer</h2>');
});
