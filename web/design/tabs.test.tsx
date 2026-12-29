import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Avatar, Choice, Switch } from "./controls.tsx";
import { atKey, Tabs } from "./tabs.tsx";

const all = [
  { id: "about", name: "About", sign: "doc" },
  { id: "lots", name: "Lots" },
  { id: "tests", name: "Tests" },
] as const;

test("the arrows go round the tabs, and other keys do nothing", () => {
  expect(atKey("ArrowRight", 0, 3)).toBe(1);
  expect(atKey("ArrowRight", 2, 3)).toBe(0);
  expect(atKey("ArrowLeft", 0, 3)).toBe(2);
  expect(atKey("Home", 2, 3)).toBe(0);
  expect(atKey("End", 0, 3)).toBe(2);
  expect(atKey("Enter", 1, 3)).toBeUndefined();
});

test("one tab is chosen, and only that one is a stop for the keyboard", () => {
  const drawn = renderToStaticMarkup(<Tabs name="Parts of the page" all={all} at="lots" onChoose={() => undefined} />);
  expect(drawn).toContain('role="tablist" aria-label="Parts of the page"');
  expect(drawn.match(/aria-selected="true"/g)).toHaveLength(1);
  expect(drawn).toMatch(/aria-selected="true"[^>]*tabindex="0"[^>]*>Lots/);
  expect(drawn.match(/tabindex="-1"/g)).toHaveLength(2);
});

test("a switch says whether it is on, and what for", () => {
  expect(renderToStaticMarkup(<Switch name="Show a page at a link" isOn onTurn={() => undefined} />)).toContain('role="switch" aria-checked="true" aria-label="Show a page at a link"');
});

test("of a few things one is chosen, with the keys of the browser", () => {
  const drawn = renderToStaticMarkup(<Choice name="Colours" all={[{ id: "light", name: "Light" }, { id: "dark", name: "Dark" }]} at="dark" onChoose={() => undefined} />);
  expect(drawn.match(/type="radio"/g)).toHaveLength(2);
  expect(drawn).toMatch(/checked=""[^>]*value="dark"|value="dark"[^>]*checked=""/);
});

test("a person has the first letter of their name, and an agent its sign", () => {
  expect(renderToStaticMarkup(<Avatar name="ana" />)).toContain(">A<");
  expect(renderToStaticMarkup(<Avatar name="reporter" isAgent />)).toContain("<svg");
});
