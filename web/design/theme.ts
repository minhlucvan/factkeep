import { contrast, fromHex, hex, type Color } from "./color.ts";

/** What a team or a person chooses. All other colours are worked out from it. */
export type Theme = { v: 1; name: string; accent: string; neutral: Neutral; contrast: Contrast };

const NEUTRALS = ["warm", "cool", "plain"] as const;
const CONTRASTS = ["soft", "normal", "more"] as const;
export type Neutral = (typeof NEUTRALS)[number];
export type Contrast = (typeof CONTRASTS)[number];

/** One colour for light and one for dark. */
type Pair = readonly [light: string, dark: string];
const NAMES = ["bg", "side", "ink", "soft", "line", "hover", "act", "on", "sel"] as const;
type Name = (typeof NAMES)[number];
export type Values = Record<Name, Pair>;

/** The approved design. A test compares it with `base.css`. */
export const OURS: Values = {
  bg: ["#ffffff", "#191919"],
  side: ["#f8f7f5", "#202020"],
  ink: ["#23211e", "#e8e6e2"],
  soft: ["#6f6b64", "#9d9991"],
  line: ["#e8e6e2", "#33322f"],
  hover: ["#f0eeeb", "#2a2927"],
  act: ["#1f5fbf", "#7fb0f5"],
  on: ["#ffffff", "#0f1f36"],
  sel: ["#dce9fb", "#21375a"],
};
const GRAYS = ["bg", "side", "ink", "soft", "line", "hover"] as const;
/** Words stand on these. */
const GROUNDS = ["bg", "side", "hover", "sel"] as const;

/** `oklch(0.55 0.12 230)`: how light, how strong, and which colour. */
const ACCENT = /^oklch\((0|1|0?\.\d{1,4}) (0|0?\.\d{1,4}) (\d{1,3}(?:\.\d{1,2})?)\)$/;
/** A name can hold no address and nothing that means something elsewhere. */
const NAME = /^[\p{L}\p{N}][\p{L}\p{N} '&-]{0,39}$/u;

const one = <Word extends string>(words: readonly Word[], said: unknown): Word | undefined =>
  words.find((word) => word === said);

/** Reads a theme that somebody stored. Whatever does not fit is refused, and says which field is wrong. */
export function read(said: unknown): { theme: Theme } | { problem: string } {
  if (typeof said !== "object" || said === null || Array.isArray(said)) return { problem: "A theme is a list of fields." };
  const { v, name, accent, neutral, contrast, ...more } = said as Record<string, unknown>;
  const unknown = Object.keys(more)[0];
  if (unknown !== undefined) return { problem: `A theme has no field "${unknown.slice(0, 40)}": take it out.` };
  if (v !== 1) return { problem: 'The field "v" is 1. A newer number needs a newer Factkeep.' };
  if (typeof name !== "string" || !NAME.test(name)) return { problem: 'The field "name" has 1 to 40 letters, digits and spaces.' };
  if (typeof accent !== "string" || !color(accent)) {
    return { problem: 'The field "accent" is a colour such as "oklch(0.55 0.12 230)".' };
  }
  const [gray, strength] = [one(NEUTRALS, neutral), one(CONTRASTS, contrast)];
  if (!gray) return { problem: `The field "neutral" is one of ${NEUTRALS.join(", ")}.` };
  if (!strength) return { problem: `The field "contrast" is one of ${CONTRASTS.join(", ")}.` };
  return { theme: { v, name, accent, neutral: gray, contrast: strength } };
}

function color(accent: string): Color | undefined {
  const [, light, strong, hue] = ACCENT.exec(accent) ?? [];
  const read = { light: Number(light), strong: Number(strong), hue: Number(hue) };
  return light !== undefined && read.hue <= 360 ? read : undefined;
}

/** Moves a colour away from its grounds, until it can be read on each of them. */
function readable(wanted: Color, grounds: string[], least: number): string {
  const isOnLight = contrast(grounds[0]!, "#000000") > contrast(grounds[0]!, "#ffffff");
  for (let step = 0; step <= 200; step++) {
    const light = wanted.light + (isOnLight ? -step : step) / 200;
    const found = hex({ ...wanted, light: Math.min(1, Math.max(0, light)) });
    if (grounds.every((ground) => contrast(found, ground) >= least)) return found;
  }
  return isOnLight ? "#000000" : "#ffffff";
}

/** All colours for light and dark, and whether the accent had to change so that people can read it. */
export function colors(theme: Theme): { values: Values; isMoved: boolean } {
  const accent = color(theme.accent);
  if (!accent) throw new Error("a theme has to be read before it is used");
  const { neutral, contrast: wanted } = theme;
  const least = { soft: 4.5, normal: 4.5, more: 7 }[wanted];

  const gray = (name: Name, way: 0 | 1): string => {
    const ours = fromHex(OURS[name][way]);
    if (neutral === "warm") return OURS[name][way];
    return hex(neutral === "plain" ? { ...ours, strong: 0 } : { ...ours, hue: 250, strong: Math.max(ours.strong, 0.004) });
  };
  const way = (at: 0 | 1): { found: Record<Name, string>; isMoved: boolean } => {
    const found = Object.fromEntries(GRAYS.map((name) => [name, gray(name, at)])) as Record<Name, string>;
    found.sel = hex({ ...accent, light: at ? 0.33 : 0.93, strong: Math.min(accent.strong, at ? 0.07 : 0.03) });
    const grounds = GROUNDS.map((name) => found[name]);
    if (wanted === "more") {
      found.ink = at ? "#ffffff" : "#000000";
      // Lines that divide have to be seen too.
      found.line = readable(fromHex(found.line), [found.bg], 3);
    }
    if (wanted === "soft") {
      const ink = fromHex(found.ink);
      found.ink = hex({ ...ink, light: ink.light + (at ? -0.08 : 0.12) });
    }
    found.ink = readable(fromHex(found.ink), grounds, 7);
    found.soft = readable(fromHex(found.soft), grounds, least);
    // Dark needs the same colour much lighter, so there only a change of the colour itself would count.
    found.act = readable(at ? { ...accent, light: Math.max(accent.light, 0.75) } : accent, grounds, least);
    const isMoved = !at && Math.abs(fromHex(found.act).light - accent.light) > 0.02;
    const on = [hex({ light: at ? 0.24 : 0.99, strong: 0.03, hue: accent.hue }), "#ffffff", "#000000"];
    found.on = on.find((color) => contrast(color, found.act) >= least) ?? "#ffffff";
    return { found, isMoved };
  };
  const [light, dark] = [way(0), way(1)];
  const values = Object.fromEntries(NAMES.map((name) => [name, [light.found[name], dark.found[name]] as const]));
  return { values: values as Values, isMoved: light.isMoved };
}

/** What the computer of a person asks for. */
export type Needs = { moreContrast: boolean };

/** The look of the page. What a person needs comes first, then their own choice, then that of the team, then ours.
 *
 * Nothing means our own look, as it stands in `base.css`. */
export function look(needs: Needs, own: Theme | undefined, team: Theme | undefined): Values | undefined {
  const theme = own ?? team ?? (needs.moreContrast ? PLAIN : undefined);
  if (!theme) return undefined;
  return colors(needs.moreContrast ? { ...theme, contrast: "more" } : theme).values;
}

/** Our own look, as a theme. */
const PLAIN: Theme = { v: 1, name: "Factkeep", accent: "oklch(0.5016 0.1641 259)", neutral: "warm", contrast: "normal" };

/** Puts the colours on the page, or takes them away. */
export function wear(style: Pick<CSSStyleDeclaration, "setProperty" | "removeProperty">, values: Values | undefined): void {
  for (const name of NAMES) {
    if (values) style.setProperty(`--${name}`, `light-dark(${values[name][0]}, ${values[name][1]})`);
    else style.removeProperty(`--${name}`);
  }
}
