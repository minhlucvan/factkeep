import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import more from "../../design/more.css?raw";
import { Value } from "./cell.tsx";

// Scenario: web-pages: A label in a list is as quiet as the words around it
test("the quiet colour of a list and a card reaches a value, which stands in a part of its own", () => {
  expect(renderToStaticMarkup(<Value value="Done" kind="choice" />)).toMatch(/^<span class="several"><span class="tag /);
  // So the rule asks for a label anywhere in them, and not only right below.
  expect(/([^\n]*) \{\n {2}color: light-dark\(color-mix\(in srgb, var\(--ink\) var\(--quiet-light\)/.exec(more)?.[1]).toBe(":is(.lst .a .soft, .card div) .tag");
});
