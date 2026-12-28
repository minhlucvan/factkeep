import type { Face } from "../../client/shapes.ts";
import { isPageSign, type PageSign } from "../../design/signs.tsx";
import { isColor, type Color, type Look } from "../../design/tile.tsx";

/** The signs to choose from, in the order of the design, and what people call them. */
export const ICONS = {
  doc: "Page",
  sun: "Sun",
  pen: "Pen",
  agent: "Robot",
  book: "Book",
  folder: "Folder",
  bulb: "Light bulb",
  star: "Star",
  flag: "Flag",
  people: "People",
  key: "Key",
  box: "Box",
  cart: "Cart",
  truck: "Truck",
  cup: "Cup",
  leaf: "Leaf",
  drop: "Drop",
  loaf: "Bread",
  bean: "Bean",
  pic: "Picture",
  sheet: "Table",
} as const satisfies Partial<Record<PageSign, string>>;
export const COLORS: Record<Color, string> = { grey: "Grey", red: "Red", orange: "Orange", yellow: "Yellow", green: "Green", teal: "Teal", blue: "Blue", pink: "Pink" };

/** What a person chose, as the menu names it. */
export const iconId = (name: string): string => `icon:${name}`;
export const colorId = (name: string): string => `color:${name}`;

/** What the page looks like after this choice, or nothing if that changes nothing. `shown` is how it looks now, also by the
 * rule of the app. */
export function withChoice(was: Face, shown: Look, id: string): Face | undefined {
  const [what, word = ""] = id.split(":");
  if (what === "icon" && isPageSign(word)) return was.icon === word ? undefined : { ...was, icon: word };
  // A page has a colour only together with a sign, so it keeps the one that is seen.
  if (what === "color" && isColor(word)) return was.color === word ? undefined : { ...was, icon: was.icon ?? shown.sign, color: word };
  return undefined;
}

/** The entries that stand for how somebody chose that it looks. By the rule of the app, none does. */
export const chosenIn = (was: Face, shown: Look): string[] => [
  ...(was.icon !== undefined && shown.own === undefined ? [iconId(shown.sign)] : []),
  ...(was.color !== undefined ? [colorId(was.color)] : []),
];

/** What was chosen last. The page says it only a moment later, and whoever chooses again meanwhile means the newer one. */
export const lookNow = (page: { version: number; look: Face }, chosen: { version: number; look: Face } | undefined): Face =>
  chosen && chosen.version > page.version ? chosen.look : page.look;
