import { expect, test } from "vitest";

import css from "./app.css?raw";
import { contrast, fromHex, hex } from "./color.ts";
import { colors, look, OURS, read, wear, type Theme, type Values } from "./theme.ts";

const theme = (more: Partial<Theme> = {}): Theme => ({ v: 1, name: "Harbor", accent: "oklch(0.55 0.12 230)", neutral: "cool", contrast: "normal", ...more });
/** `#fff` for `#ffffff`, as the design writes it. */
const short = (color: string) => color.replace(/^#(.)\1(.)\2(.)\3$/, "#$1$2$3");
const calm = { moreContrast: false };

test("our own look stands in app.css, and theme.ts has the same colours", () => {
  for (const [name, [light, dark]] of Object.entries(OURS)) {
    expect(css).toContain(`--${name}:light-dark(${short(light)},${short(dark)})`);
  }
});

test("a colour goes there and back", () => {
  for (const color of ["#1f5fbf", "#ffffff", "#000000", "#faefc3", "#ad3027"]) expect(hex(fromHex(color))).toBe(color);
  expect(contrast("#ffffff", "#000000")).toBeCloseTo(21);
  expect(contrast("#777777", "#ffffff")).toBeCloseTo(4.48, 1);
});

/** Words on each ground, words in the accent, and words on it. */
function worst(values: Values): number {
  const all = [0, 1].flatMap((way) => {
    const at = (name: keyof Values) => values[name][way]!;
    const grounds = [at("bg"), at("side"), at("hover"), at("sel")];
    const words = [at("ink"), at("soft"), at("act")];
    return [contrast(at("on"), at("act")), ...grounds.flatMap((ground) => words.map((word) => contrast(word, ground)))];
  });
  return Math.min(...all);
}

/// Scenario: web-look: A color that nobody can read
test("words can be read with every accent, in light and in dark", () => {
  const pale = colors(theme({ accent: "oklch(0.97 0.1 105)" }));
  expect(pale.isMoved).toBe(true);
  expect(worst(pale.values)).toBeGreaterThanOrEqual(4.5);
  expect(colors(theme({ accent: "oklch(0.45 0.12 230)" })).isMoved).toBe(false);
  for (const neutral of ["warm", "cool", "plain"] as const) {
    for (const strength of ["soft", "normal", "more"] as const) {
      for (let light = 0; light <= 1; light += 0.1) {
        for (let hue = 0; hue < 360; hue += 24) {
          for (const strong of [0, 0.12, 0.37]) {
            const accent = `oklch(${+light.toFixed(1)} ${strong} ${hue})`;
            const { values } = colors(theme({ accent, neutral, contrast: strength }));
            expect(worst(values), `${accent} ${neutral} ${strength}`).toBeGreaterThanOrEqual(strength === "more" ? 7 : 4.5);
          }
        }
      }
    }
  }
});

/// Scenario: web-look: A theme tries more
test("a theme with anything more is refused, and the field is named", () => {
  expect(read(theme())).toEqual({ theme: theme() });
  const bad: [object, string][] = [
    [{ ...theme(), css: "body { display: none }" }, '"css"'],
    [{ ...theme(), logo: "http://example.com/a.png" }, '"logo"'],
    [theme({ name: "https://example.com" }), '"name"'],
    [theme({ name: "a".repeat(41) }), '"name"'],
    ...["red", "url(http://example.com)", "oklch(0.5 0.1 230); --ink: red", "oklch(2 0.1 230)", "oklch(0.5 0.1 361)", "oklch(0.5 0.1 230)\n"].map(
      (accent): [object, string] => [theme({ accent }), '"accent"'],
    ),
    [{ ...theme(), neutral: "pink" }, '"neutral"'],
    [{ ...theme(), contrast: "none" }, '"contrast"'],
    [{ ...theme(), v: 2 }, '"v"'],
    [[theme()], "list of fields"],
  ];
  for (const [said, named] of bad) expect(read(said), JSON.stringify(said)).toEqual({ problem: expect.stringContaining(named) });
});

/// Scenario: web-look: A team has a theme with low contrast
test("what a person needs comes first, then their own choice, then that of the team", () => {
  const [own, team] = [theme({ accent: "oklch(0.45 0.15 30)" }), theme({ contrast: "soft" })];
  expect(look(calm, undefined, undefined)).toBeUndefined();
  expect(look(calm, undefined, team)).toEqual(colors(team).values);
  expect(look(calm, own, team)).toEqual(colors(own).values);
  const needed = look({ moreContrast: true }, undefined, team)!;
  expect(worst(needed)).toBeGreaterThanOrEqual(7);
  // It is still the colour of the team.
  expect(Math.abs(fromHex(needed.act[0]).hue - 230)).toBeLessThan(8);
  expect(worst(look({ moreContrast: true }, undefined, undefined)!)).toBeGreaterThanOrEqual(7);
});

test("the colours go onto the page one by one, and leave it again", () => {
  const page = new Map<string, string>();
  const style = { setProperty: (name: string, value: string | null) => void page.set(name, value ?? ""), removeProperty: (name: string) => (page.delete(name), "") };
  wear(style, colors(theme()).values);
  expect(page.size).toBe(9);
  expect([...page.values()].every((value) => /^light-dark\(#[0-9a-f]{6}, #[0-9a-f]{6}\)$/.test(value))).toBe(true);
  wear(style, undefined);
  expect(page.size).toBe(0);
});
