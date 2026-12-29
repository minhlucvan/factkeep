import { useState } from "react";

import type { BriefShown, Places } from "../client/shapes.ts";
import { Dialog } from "../design/dialog.tsx";
import { Menu, type MenuItem } from "../design/menu.tsx";
import { Sign, type SignName } from "../design/signs.tsx";
import { Tile } from "../design/tile.tsx";
import { Before, nameOfBrief, Need, OneBrief, useBrief, useBriefs } from "./brief-window.tsx";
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

/** What a place is called. One that comes to be with its first page has no name yet. */
const nameIn = (places: readonly Listed[], key: string): string | undefined => {
  const top = places.find((one) => one.key === key);
  return top ? nameOf(top) : key.includes("/") ? placeName(key) : undefined;
};

/** The window that begins a page. `onBegin` makes it and goes there, and what it throws is said here. */
export function Window({ below, onPlace, onBegin, onClose }: { below: string; onPlace: (below: string) => void; onBegin: (kind: KindOfPage) => Promise<void>; onClose: () => void }) {
  const [why, setWhy] = useState("");
  const { isKnown, briefs } = useBriefs();
  const [asked, setAsked] = useState<BriefShown>();
  /** What they asked before, while they say it in other words. */
  const [again, setAgain] = useState<BriefShown>();
  const brief = useBrief(asked);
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
  if (brief) {
    const into = nameIn(value?.places ?? [], brief.place);
    return (
      <Dialog isWide name={nameOfBrief(brief)} beside={into && <span className="soft">in {into}</span>} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
        <OneBrief
          key={brief.brief}
          brief={brief}
          onEnd={onClose}
          onAgain={() => {
            setAgain(brief);
            setAsked(undefined);
          }}
        />
      </Dialog>
    );
  }
  return (
    <Dialog isWide name="New page" beside={place} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      {isKnown && (
        <>
          <Before briefs={briefs.filter((one) => one.brief !== again?.brief)} onOpen={(brief) => setAsked(briefs.find((one) => one.brief === brief))} />
          <Need below={below} again={again} onAsked={setAsked} />
        </>
      )}
      <Begin why={why} onBegin={begin} isSecond={isKnown} />
      <p className="soft fast">Hold ⌥ while you press + and an empty page opens at once.</p>
    </Dialog>
  );
}

/** What one can begin with. Each opens its page with one press. */
export function Begin({ why, onBegin, isSecond = false }: { why: string; isSecond?: boolean; onBegin: (kind: KindOfPage) => void }) {
  return (
    <>
      <h3>{isSecond ? "Or begin with" : "Begin with"}</h3>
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
