import { isCover, type CoverName } from "../../design/covers.tsx";
import type { Face } from "../../client/shapes.ts";

/** What the menu offers has this in the place of a name, and no cover has it. */
export const NONE = "none";

/** What the page looks like with another cover, or nothing if that changes nothing. Its sign and its colour stay. */
export function withCover(was: Face, chosen: string): Face | undefined {
  const { cover, ...others } = was;
  if (chosen === NONE) return cover ? others : undefined;
  return isCover(chosen) && chosen !== cover ? { ...others, cover: chosen } : undefined;
}

/** The picture that this app can draw. A newer server may know more of them. */
export const coverOf = (look: Face | undefined): CoverName | undefined => (isCover(look?.cover) ? look.cover : undefined);
