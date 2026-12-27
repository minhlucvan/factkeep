import { expect, test } from "vitest";

import css from "./app.css?raw";
import { inRem } from "./rem.ts";

test("each size of letters is turned, and 16 pixels are 1rem", () => {
  expect(inRem("a{font:16px/1.55 Inter;padding:4px 6px}b{font-size:14.5px;height:28px}")).toBe("a{font:1rem/1.55 Inter;padding:4px 6px}b{font-size:0.90625rem;height:28px}");
  expect(inRem("a{font:italic 600 14px/20px x}i{font-size: 17px!important}")).toBe("a{font:italic 600 0.875rem/20px x}i{font-size: 1.0625rem!important}");
});

test("nothing else is turned", () => {
  const other = "a{font:inherit;width:18px}b{font-size:1.85em;margin:3px}@media(max-width:800px){c{font-weight:600;padding:2px}}d{font-family:x;top:4px}";
  expect(inRem(other)).toBe(other);
});

test("in the style of the design every size of letters is turned, and all else is as it was", () => {
  const turned = inRem(css);
  expect(turned).not.toMatch(/font(-size)?:[^;}]*?\dpx/);
  expect(turned.match(/rem/g)).toHaveLength(css.match(/font(-size)?:[^;}]*?\dpx/g)?.length ?? 0);
  expect(turned.replace(/(\d*\.?\d+)rem/g, (_, size: string) => `${Number(size) * 16}px`)).toBe(css);
});

/** The style is that of the approved design, `knowledge-app-prototype/app.css`, and only a new one of those replaces it.
 * What the app needs beside it stands in `design/more.css`. */
test("the style of the design is byte for byte as it was approved", async () => {
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(css)));
  expect([...hash].map((one) => one.toString(16).padStart(2, "0")).join("")).toBe("d646ecb0a147ca8c710ddab7dbc493c5d47adda1664653fd6378e578fde4feec");
});
