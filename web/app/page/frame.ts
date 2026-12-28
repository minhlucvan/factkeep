import type { Frame } from "../../client/shapes.ts";
import type { PageLook } from "../frame/index.tsx";

/** How a page is shown, as its menu has it. */
export const lookIn = ({ font, wide, small, locked }: Frame): PageLook => ({ ...(font && { font }), isWide: wide === true, isSmall: small === true, isLocked: locked === true });

type Change = { font?: Frame["font"] | null; wide?: boolean; small?: boolean; locked?: boolean };
/** The one thing that a person changed, or nothing. All others stay as they are by then, whoever changed them. */
export function frameChange(was: Frame, now: PageLook): Change | undefined {
  const { font, isWide, isSmall, isLocked } = lookIn(was);
  if (font !== now.font) return { font: now.font ?? null };
  if (isWide !== now.isWide) return { wide: now.isWide === true };
  if (isSmall !== now.isSmall) return { small: now.isSmall === true };
  return isLocked === now.isLocked ? undefined : { locked: now.isLocked === true };
}
