import type { Face } from "../../client/shapes.ts";
import { Menu, type MenuItem } from "../../design/menu.tsx";
import { isPageSign, type SignName } from "../../design/signs.tsx";
import { isColor, Tile, type Look } from "../../design/tile.tsx";
import { chosenIn, colorId, COLORS, iconId, ICONS, withChoice } from "./icon.ts";

/** The entry for no choice of one's own. */
const BY_RULE = "by-rule";

/** The large tile above the title. A press on it offers other signs and colours. `rule` is what it looks like if nobody chose
 * anything, where the signs do not have that. */
export function IconMenu({ look, shown, rule, onLook }: { look: Face; shown: Look; rule?: { name: string; sign: SignName } | undefined; onLook: (now: Face) => Promise<boolean> }) {
  const chosen = chosenIn(look, shown);
  const icons: MenuItem[] = Object.entries(ICONS).map(([word, name]) => ({ id: iconId(word), name, ...(isPageSign(word) && { sign: word }), isChosen: chosen.includes(iconId(word)) }));
  const colors = Object.entries(COLORS).map(([word, name]) => ({ id: colorId(word), name, ...(isColor(word) && { swatch: word }), isChosen: chosen.includes(colorId(word)) }));
  if (rule) icons.unshift({ id: BY_RULE, ...rule, isChosen: look.icon === undefined });
  const choose = (id: string) => {
    if (id === BY_RULE) {
      const { icon, color, ...others } = look;
      if (icon !== undefined || color !== undefined) void onLook(others);
      return;
    }
    const now = withChoice(look, shown, id);
    if (now) void onLook(now);
  };
  return <Menu trigger={<Tile look={shown} isLarge says="Change the icon" />} groups={[{ name: "Icon", isGrid: true, items: icons }, { name: "Colour", items: colors }]} onChoose={choose} />;
}
