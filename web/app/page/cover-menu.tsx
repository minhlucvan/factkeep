import { useEffect, useRef, useState, type ReactElement } from "react";

import type { Face, Found } from "../../client/shapes.ts";
import { COVERS, CoverPicture } from "../../design/covers.tsx";
import { Choosing } from "../../design/choosing.tsx";
import { Menu } from "../../design/menu.tsx";
import { foundBy } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { coverOf, NONE, withCover, withPicture } from "./cover.ts";

const NAMES = { shelf: "Shelf", field: "Field", stripes: "Stripes", sea: "Sea", dots: "Dots" };

/** Nobody waits for the answer to half a word. */
const PAUSE = 150;
const OWN = "own";

type Own = {
  look: Face;
  /** Says whether it worked. */
  onLook: (now: Face) => Promise<boolean>;
};

/** What chooses a cover. With one it stands on the picture, and without one above the title. */
export function useCover(own: Own | undefined): { cover: ReactElement | undefined; add: ReactElement | undefined; open: () => void } {
  const button = useRef<HTMLButtonElement>(null);
  const isLed = useRef(false);
  const [isFinding, setFinding] = useState(false);
  const cover = own && coverOf(own.look);
  const isThere = Boolean(cover || own?.look.picture);
  /** Whoever went on meanwhile keeps the keyboard. */
  const lead = () => {
    if (!document.activeElement || document.activeElement === document.body) button.current?.focus();
  };
  // The button moves with the first cover and with the last one, and the keyboard goes with it.
  useEffect(() => {
    if (isLed.current) lead();
    isLed.current = false;
  }, [isThere]);
  if (!own) return { cover: undefined, add: undefined, open: () => undefined };
  const { look, onLook } = own;
  const put = async (now: Face | undefined) => {
    isLed.current = now !== undefined;
    if (!now || !(await onLook(now))) isLed.current = false;
    lead();
  };
  const choose = async (id: string) => (id === OWN ? setFinding(true) : put(withCover(look, id)));
  const menu = (words: string) => (
    <>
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
            { id: OWN, name: "An image of this space…", sign: "doc" as const, isLeading: true },
            // One that this app cannot draw has no picture with a button on it.
            ...(look.cover && !cover && !look.picture ? [{ id: NONE, name: "No cover", sign: "close" as const, isLeading: true }] : []),
          ],
        },
      ]}
      onChoose={(id) => void choose(id)}
    />
    {isFinding && <Finding at={() => button.current} onClose={() => setFinding(false)} onImage={(key) => put(withPicture(look, key))} />}
    </>
  );
  const change = isThere && (
    <div className="ways">
      {menu("Change cover")}
      <button type="button" onClick={() => void choose(NONE)}>
        Remove
      </button>
    </div>
  );
  return { cover: change || undefined, add: isThere ? undefined : menu("Add a cover"), open: () => void setTimeout(() => button.current?.click()) };
}

/** Looks for an image by its name. The server says no to whatever is none. */
function Finding({ at, onClose, onImage }: { at: () => HTMLElement | null; onClose: () => void; onImage: (key: string) => Promise<void> }) {
  const [words, setWords] = useState("");
  const [asked, setAsked] = useState("");
  useEffect(() => {
    const timer = setTimeout(() => setAsked(words.trim()), PAUSE);
    return () => clearTimeout(timer);
  }, [words]);
  const { value } = useAnswer<Found>(asked ? foundBy(asked) : null);
  // What the editor opens is text, and a table is no image either.
  const all = (value?.found ?? []).filter(({ opens, table }) => !opens && !table).map(({ key, title }) => ({ id: key, name: title, says: key, sign: "doc" as const }));
  return <Choosing name="Which image?" hint="Find an image by its name" at={at} isOpen onClose={onClose} words={words} onWords={setWords} all={all} onChoose={(key) => onImage(key).then(onClose)} />;
}
