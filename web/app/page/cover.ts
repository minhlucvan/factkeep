import { isCover, type CoverName } from "../../design/covers.tsx";
import type { Face } from "../../client/shapes.ts";

/** What the menu offers has this in the place of a name, and no cover has it. */
export const NONE = "none";

/** What the page looks like with another cover, or nothing if that changes nothing. Its sign and its colour stay. */
export function withCover(was: Face, chosen: string): Face | undefined {
  const { cover, picture, ...others } = was;
  if (chosen === NONE) return cover || picture ? others : undefined;
  return isCover(chosen) && chosen !== cover ? { ...others, cover: chosen } : undefined;
}

/** The look with this image of the space above the page, or nothing if it stands there already. */
export function withPicture({ cover: _, ...was }: Face, picture: string): Face | undefined {
  return was.picture === picture ? undefined : { ...was, picture };
}

/** Where the image comes from. It asks for the login as every page does. */
export const imageOf = (key: string): string => `/v1/page/content?${new URLSearchParams({ key })}`;

/** The picture that this app can draw. A newer server may know more of them. */
export const coverOf = (look: Face | undefined): CoverName | undefined => (isCover(look?.cover) ? look.cover : undefined);
