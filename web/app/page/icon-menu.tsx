import type { Face } from "../../client/shapes.ts";
import { Menu } from "../../design/menu.tsx";
import { isPageSign } from "../../design/signs.tsx";
import { isColor, Tile, type Look } from "../../design/tile.tsx";
import { chosenIn, colorId, COLORS, iconId, ICONS, withChoice } from "./icon.ts";

/** The large tile above the title. A press on it offers other signs and colours. */
export function IconMenu({ look, shown, onLook }: { look: Face; shown: Look; onLook: (now: Face) => Promise<boolean> }) {
  const chosen = chosenIn(look, shown);
  const icons = Object.entries(ICONS).map(([word, name]) => ({ id: iconId(word), name, ...(isPageSign(word) && { sign: word }), isChosen: chosen.includes(iconId(word)) }));
  const colors = Object.entries(COLORS).map(([word, name]) => ({ id: colorId(word), name, ...(isColor(word) && { swatch: word }), isChosen: chosen.includes(colorId(word)) }));
  const choose = (id: string) => {
    const now = withChoice(look, shown, id);
    if (now) void onLook(now);
  };
  return <Menu trigger={<Tile look={shown} isLarge says="Change the icon" />} groups={[{ name: "Icon", isGrid: true, items: icons }, { name: "Colour", items: colors }]} onChoose={choose} />;
}
