import { useEffect, useRef, type ReactElement } from "react";

import type { Face } from "../../client/shapes.ts";
import { COVERS, CoverPicture } from "../../design/covers.tsx";
import { Menu } from "../../design/menu.tsx";
import { coverOf, NONE, withCover } from "./cover.ts";

const NAMES = { shelf: "Shelf", field: "Field", stripes: "Stripes", sea: "Sea", dots: "Dots" };

type Own = {
  look: Face;
  /** Says whether it worked. */
  onLook: (now: Face) => Promise<boolean>;
};

/** What chooses a cover. With one it stands on the picture, and without one above the title. */
export function useCover(own: Own | undefined): { cover: ReactElement | undefined; add: ReactElement | undefined; open: () => void } {
  const button = useRef<HTMLButtonElement>(null);
  const isLed = useRef(false);
  const cover = own && coverOf(own.look);
  /** Whoever went on meanwhile keeps the keyboard. */
  const lead = () => {
    if (!document.activeElement || document.activeElement === document.body) button.current?.focus();
  };
  // The button moves with the first cover and with the last one, and the keyboard goes with it.
  useEffect(() => {
    if (isLed.current) lead();
    isLed.current = false;
  }, [cover]);
  if (!own) return { cover: undefined, add: undefined, open: () => undefined };
  const { look, onLook } = own;
  const choose = async (id: string) => {
    const now = withCover(look, id);
    isLed.current = now !== undefined;
    if (!now || !(await onLook(now))) isLed.current = false;
    lead();
  };
  const menu = (words: string) => (
    <Menu
      trigger={
        <button ref={button} type="button">
          {words}
        </button>
      }
      groups={[
        {
          items: [
            ...COVERS.map((name) => ({ id: name, name: NAMES[name], picture: <CoverPicture name={name} isSmall />, isChosen: name === cover, isLeading: true })),
            // One that this app cannot draw has no picture with a button on it.
            ...(look.cover && !cover ? [{ id: NONE, name: "No cover", sign: "close" as const, isLeading: true }] : []),
          ],
        },
      ]}
      onChoose={(id) => void choose(id)}
    />
  );
  const change = cover && (
    <div className="ways">
      {menu("Change cover")}
      <button type="button" onClick={() => void choose(NONE)}>
        Remove
      </button>
    </div>
  );
  return { cover: change, add: cover ? undefined : menu("Add a cover"), open: () => void setTimeout(() => button.current?.click()) };
}
