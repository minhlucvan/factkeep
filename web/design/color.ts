/** A colour by how light it is (0 to 1), how strong, and which one (0 to 360). */
export type Color = { light: number; strong: number; hue: number };

const toLinear = (part: number): number => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4);
const fromLinear = (part: number): number => (part <= 0.0031308 ? part * 12.92 : 1.055 * part ** (1 / 2.4) - 0.055);

/** Red, green and blue, before they are cut to what a screen can show. */
function linear({ light, strong, hue }: Color): [number, number, number] {
  const [a, b] = [strong * Math.cos((hue * Math.PI) / 180), strong * Math.sin((hue * Math.PI) / 180)];
  const l = (light + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (light - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (light - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
}

/** As a screen shows it, such as `#1f5fbf`. If no screen can show it, it gets less strong and keeps its light. */
export function hex(color: Color): string {
  let now = color;
  while (now.strong > 0 && linear(now).some((part) => part < -0.0005 || part > 1.0005)) {
    now = { ...now, strong: Math.max(0, now.strong - 0.004) };
  }
  const part = (value: number) =>
    Math.round(255 * Math.min(1, Math.max(0, fromLinear(Math.max(0, value)))))
      .toString(16)
      .padStart(2, "0");
  return `#${linear(now).map(part).join("")}`;
}

const parts = (color: string): [number, number, number] => {
  const at = (from: number) => toLinear(parseInt(color.slice(from, from + 2), 16) / 255);
  return [at(1), at(3), at(5)];
};

export function fromHex(color: string): Color {
  const [r, g, b] = parts(color);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const c = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  const light = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  return { light, strong: Math.hypot(a, c), hue: ((Math.atan2(c, a) * 180) / Math.PI + 360) % 360 };
}

/** How well one can be read on the other, from 1 to 21, as WCAG 2 counts it. */
export function contrast(one: string, two: string): number {
  const bright = (color: string) => {
    const [r, g, b] = parts(color);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const [low, high] = [bright(one), bright(two)].sort((a, b) => a - b) as [number, number];
  return (high + 0.05) / (low + 0.05);
}
