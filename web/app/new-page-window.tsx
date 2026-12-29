import { useState } from "react";

import type { BriefShown, KindList, KindShown, Places } from "../client/shapes.ts";
import { Dialog } from "../design/dialog.tsx";
import { Menu, type MenuItem } from "../design/menu.tsx";
import { Sign } from "../design/signs.tsx";
import { Tile, type Look } from "../design/tile.tsx";
import { homeOf } from "./brief.ts";
import { Before, nameOfBrief, Need, OneBrief, useBrief, useBriefs } from "./brief-window.tsx";
import { isApart } from "./frame/index.tsx";
import { lookOf } from "./looks.ts";
import "./new-page.css";
import { KINDS as TEMPLATES, type KindOfPage, type Template } from "./page/index.tsx";
import { usePlace } from "./place.ts";
import { KINDS, placesIn } from "./questions.ts";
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

export type Start = { id: KindOfPage; name: string; says: string; look: Look };
const templates = Object.entries(TEMPLATES).map(([id, { name, says, sign, tone }]): Start => ({ id: id as Template, name, says, look: { sign, tone } }));
const EMPTY = templates[0]!;
/** Those that come first, and those that have a place of their own where one makes them. */
const FIRST = ["types/meeting", "types/project", "types/decision"];
const APART = ["types/task", "types/policy", "types/mandate"];

/** What one can begin with. The kinds of the space take the place of the templates, that of the place first. A server without
 * kinds says `null`, and while nobody knows it there is only the empty page. */
export function startsOf(kinds: readonly KindShown[] | null | undefined, below: string): Start[] {
  if (!kinds) return kinds === null ? templates : [EMPTY];
  const isHere = ({ places }: KindShown) => below !== "" && places.includes(below);
  const rank = (one: KindShown) => (isHere(one) ? -1 : FIRST.includes(one.key) ? FIRST.indexOf(one.key) : FIRST.length);
  const shown = kinds.filter((one) => isHere(one) || !APART.includes(one.key)).toSorted((a, b) => rank(a) - rank(b));
  const cards = shown.map(({ key, name, icon, color, has }): Start => ({
    id: key as KindOfPage,
    name,
    says: has.slice(0, 3).map(({ name }) => name).join(", ") || "A title and a text",
    look: lookOf(key, { ...(icon != null && { icon }), ...(color != null && { color }) }),
  }));
  // How something is done belongs in the handbook, and it has no properties, so it is no kind.
  const how = below === HANDBOOK || below.startsWith(`${HANDBOOK}/`) ? templates.filter(({ id }) => id === "how") : [];
  return [EMPTY, ...how, ...cards, { id: "tasks", name: "Tasks", says: "A list or a board", look: { sign: "list", tone: "pink" } }];
}

/** The window that begins a page. `first` is a brief to open it with. `onBegin` makes it and goes there, and what it throws is said here. */
export function Window({ below, first, onPlace, onBegin, onClose }: { below: string; first?: BriefShown | undefined; onPlace: (below: string) => void; onBegin: (kind: KindOfPage) => Promise<void>; onClose: () => void }) {
  const [why, setWhy] = useState("");
  const { isKnown, briefs } = useBriefs();
  const [asked, setAsked] = useState(first);
  /** What they asked before, while they say it in other words. */
  const [again, setAgain] = useState<BriefShown>();
  const brief = useBrief(asked);
  const { value } = useAnswer<Places>(placesIn(""));
  const kinds = useAnswer<KindList>(KINDS);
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
            // The words go where they went before, and not where the window was opened.
            onPlace(value ? homeOf(brief.place, value.places) : brief.place);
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
      <Begin starts={startsOf(kinds.value?.kinds ?? (kinds.why === undefined ? undefined : null), below)} why={why} onBegin={begin} isSecond={isKnown} />
      <p className="soft fast">Hold ⌥ while you press + and an empty page opens at once.</p>
    </Dialog>
  );
}

/** What one can begin with. Each opens its page with one press. */
export function Begin({ starts, why, onBegin, isSecond = false }: { starts: readonly Start[]; why: string; isSecond?: boolean; onBegin: (kind: KindOfPage) => void }) {
  return (
    <>
      <h3>{isSecond ? "Or begin with" : "Begin with"}</h3>
      <div className="starts">
        {starts.map(({ id, name, says, look }) => (
          <button key={id} type="button" onClick={() => onBegin(id)}>
            <Tile look={look} />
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
