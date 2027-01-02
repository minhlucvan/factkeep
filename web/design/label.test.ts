import { expect, test } from "vitest";

import design from "./app.css?raw";
import { contrast } from "./color.ts";
import more from "./more.css?raw";

const pair = (name: string): string[] => {
  const found = new RegExp(`--${name}:light-dark\\((#\\w+),(#\\w+)\\)`).exec(design)!;
  return found.slice(1).map((color) => (color.length === 4 ? `#${[...color.slice(1)].map((one) => one + one).join("")}` : color));
};
/** What a browser makes of `color-mix(in srgb, ink share, soft)`. */
const mixed = (ink: string, soft: string, share: number): string => {
  const at = (color: string, part: number) => Number.parseInt(color.slice(1 + part * 2, 3 + part * 2), 16);
  return `#${[0, 1, 2].map((part) => Math.round(at(ink, part) * share + at(soft, part) * (1 - share)).toString(16).padStart(2, "0")).join("")}`;
};

/// Scenario: web-pages: A label in a list is as quiet as the words around it
test("a quiet label can be read on its ground, and is no darker than that needs", () => {
  const [ink, soft] = [pair("ink"), pair("soft")];
  const tones = [...more.matchAll(/\.tone-(\w+) \{ --quiet-light: (\d+)%; --quiet-dark: (\d+)%; \}/g)];
  expect(tones.map(([, tone]) => tone)).toEqual(["grey", "red", "orange", "yellow", "green", "teal", "blue", "pink"]);
  for (const [, tone, ...shares] of tones) {
    for (const look of [0, 1]) {
      const on = (share: number) => contrast(mixed(ink[look]!, soft[look]!, share / 100), pair(tone!)[look]!);
      const share = Number(shares[look]);
      expect(on(share), `${tone} ${look}`).toBeGreaterThanOrEqual(4.5);
      if (share > 0) expect(on(share - 1), `${tone} ${look} is darker than it has to be`).toBeLessThan(4.5);
    }
  }
});
