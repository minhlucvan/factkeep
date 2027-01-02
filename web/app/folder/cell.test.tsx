import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import more from "../../design/more.css?raw";
import { TellingContext } from "../using.tsx";
import { Cell, Value } from "./cell.tsx";

/// Scenario: web-pages: A label in a list is as quiet as the words around it
test("the quiet colour of a list and a card reaches a value, which stands in a part of its own", () => {
  expect(renderToStaticMarkup(<Value value="Done" kind="choice" />)).toMatch(/^<span class="several"><span class="tag /);
  // So the rule asks for a label anywhere in them, and not only right below.
  expect(/([^\n]*) \{\n {2}color: light-dark\(color-mix\(in srgb, var\(--ink\) var\(--quiet-light\)/.exec(more)?.[1]).toBe(":is(.lst .a .soft, .card div) .tag");
});

/// Scenario: computed-values: Shown where it stands
test("nobody can type into a cell that is worked out", () => {
  const cell = (worked_out?: true) => renderToStaticMarkup(<TellingContext value={{ say: () => {}, tell: () => {} }}><Cell row={{ key: "seeds/bean", title: "Bean", opens: true, fields: { kept: "150.5" } } as never} column={{ name: "kept", id: "p-9", called: "Kept", kind: "number", ...(worked_out && { worked_out }) }} writes onPut={async () => {}} onEdit={() => {}} /></TellingContext>);
  expect(cell()).toContain("<button");
  expect(cell(true)).toBe('<span class="told">150.5</span>');
});
