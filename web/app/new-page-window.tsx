import { useState } from "react";

import type { Places } from "../client/shapes.ts";
import { Dialog } from "../design/dialog.tsx";
import { Menu, type MenuItem } from "../design/menu.tsx";
import { Sign, type SignName } from "../design/signs.tsx";
import { Tile } from "../design/tile.tsx";
import { isApart } from "./frame/index.tsx";
import { lookOf } from "./looks.ts";
import "./new-page.css";
import { KINDS, type KindOfPage } from "./page/index.tsx";
import { usePlace } from "./place.ts";
import { placesIn } from "./questions.ts";
import { useAnswer } from "./using.tsx";
import { placeName, whyOf } from "./words.ts";

type Listed = Places["places"][number];
/** Its pages are for everybody, and people write them. */
const HANDBOOK = "handbook";

const nameOf = ({ key, page, written }: Listed): string => page?.title || placeName(key, written);

/** Where a page can go: where the window was opened, then on its own, then the first places. */
export function choicesOf(places: readonly Listed[], below: string, one = places.find(({ key }) => key === below)): MenuItem[] {
  const itemOf = (it: Listed): MenuItem => ({ id: it.key, name: nameOf(it), look: lookOf(it.key, it.page), isChosen: it.key === below });
  const others = places.filter(({ key }) => key !== below && !isApart(key));
  return [...(one ? [itemOf(one)] : []), { id: "", name: "Spaces, on its own", sign: "home", isChosen: below === "" }, ...others.map(itemOf), ...places.filter(({ key }) => key === HANDBOOK && key !== below).map(itemOf)];
}

/** The window that begins a page. `onBegin` makes it and goes there, and what it throws is said here. */
export function Window({ below, onPlace, onBegin, onClose }: { below: string; onPlace: (below: string) => void; onBegin: (kind: KindOfPage) => Promise<void>; onClose: () => void }) {
  const [why, setWhy] = useState("");
  const { value } = useAnswer<Places>(placesIn(""));
  const { one } = usePlace(below || null);
  const name = below ? (one ? nameOf(one) : placeName(below)) : "Spaces";
  const begin = (kind: KindOfPage) => {
    setWhy("");
    onBegin(kind).catch((error: unknown) => setWhy(whyOf(error)));
  };
  const place = (
    <span className="goes">
      <span className="soft">in</span>
      <Menu
        trigger={
          <button type="button" className="chip" aria-label={`Where it goes: ${name}`}>
            {below ? <Tile look={lookOf(below, one?.page ?? null)} /> : <Sign name="home" />}
            <span>{name}</span>
            <Sign name="open" />
          </button>
        }
        groups={[{ name: "Where it goes", items: choicesOf(value?.places ?? [], below, one) }]}
        onChoose={onPlace}
      />
    </span>
  );
  return (
    <Dialog isWide name="New page" beside={place} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <Begin why={why} onBegin={begin} />
      <p className="soft fast">Hold ⌥ while you press + and an empty page opens at once.</p>
    </Dialog>
  );
}

/** What one can begin with. Each opens its page with one press. */
export function Begin({ why, onBegin }: { why: string; onBegin: (kind: KindOfPage) => void }) {
  return (
    <>
      <h3>Begin with</h3>
      <div className="starts">
        {(Object.entries(KINDS) as [KindOfPage, { name: string; says: string; sign: SignName; tone: (typeof KINDS)[KindOfPage]["tone"] }][]).map(([kind, { name, says, sign, tone }]) => (
          <button key={kind} type="button" onClick={() => onBegin(kind)}>
            <Tile look={{ sign, tone }} />
            <span>
              <b>{name}</b>
              <small>{says}</small>
            </span>
          </button>
        ))}
      </div>
      {why && <p role="alert">{why}</p>}
    </>
  );
}
