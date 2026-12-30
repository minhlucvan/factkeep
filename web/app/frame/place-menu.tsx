import { createContext, useContext, useMemo, useState, type ReactNode } from "react";

import type { Favourites, MovedPlace, Page as PageShown, Places, TurnedPlace } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Menu, type MenuGroup, type MenuPlace } from "../../design/menu.tsx";
import { lookOf } from "../looks.ts";
import { FAVOURITES, folderAddress, pageOf, placeIn, placesIn, touchedBy } from "../questions.ts";
import { useAnswer, useGoing, useOpening, useSpace, useTelling } from "../using.tsx";
import { isMandate, mandateAddress, many, namesIn, whyOf } from "../words.ts";
import { hereOf, isApart } from "./places.tsx";
import { addressIn, footOf, movedSays, placeItems, targetsFor, type OnePlace } from "./place-items.ts";

type Asked = OnePlace & {
  /** The hand, or the button that was pressed. */
  at: MenuPlace;
  /** What has the keyboard again when the menu closes. */
  back: HTMLElement | null;
};
const PlaceMenuContext = createContext<(asked: Asked) => void>(() => undefined);
/** Opens the menu of a page or a folder, wherever it stands on the screen. */
export const usePlaceMenu = () => useContext(PlaceMenuContext);

/** One menu for all rows. It asks for the page only when it opens. */
export function PlaceMenu({ children }: { children: ReactNode }) {
  const [asked, setAsked] = useState<Asked>();
  const [isOpen, setOpen] = useState(false);
  const open = useMemo(
    () => (one: Asked) => {
      setAsked(one);
      setOpen(true);
    },
    [],
  );
  return (
    <PlaceMenuContext value={open}>
      {children}
      {asked && <Shown asked={asked} isOpen={isOpen} onOpen={setOpen} />}
    </PlaceMenuContext>
  );
}

const TO = "to:";

function Shown({ asked, isOpen, onOpen }: { asked: Asked; isOpen: boolean; onOpen: (isOpen: boolean) => void }) {
  const { role } = useSpace().me;
  const { tab, beside } = useOpening();
  const { place } = useGoing();
  const [step, setStep] = useState("");
  const { value: page } = useAnswer<PageShown>(isOpen && !asked.isFolder && !asked.isMandate ? pageOf(asked.key) : null);
  const { value: kept } = useAnswer<Favourites>(isOpen ? FAVOURITES : null);
  const { value: places } = useAnswer<Places>(isOpen ? placesIn("") : null);
  const acts = usePlaceActs(asked);
  const what = { role, isKept: kept?.favourites.some(({ key }) => key === asked.key) ?? false, page, can: { tab: tab !== undefined, beside: beside !== undefined && !asked.isMandate && placeIn(place.path, place.query) !== asked.key }, now: Date.now() };
  const nameOf = namesIn(places?.places ?? []);
  const first = (places?.places ?? []).filter(({ key }) => key === "handbook" || !isApart(key)).map(({ key }) => ({ key, name: nameOf(key) }));
  const targets = targetsFor(asked.key, first);
  const groups: MenuGroup[] =
    step === "move"
      ? [{ name: targets.length ? "Move to" : "There is no other place yet", items: targets.map(({ key, name }) => ({ id: TO + key, name, look: key ? lookOf(key, places?.places.find((one) => one.key === key)?.page ?? null) : { sign: "home" as const, tone: "grey" as const } })) }]
      : placeItems(asked, what);
  const choose = (id: string) => {
    if (id === "move") setStep("move");
    else if (id.startsWith(TO)) void acts.move(id.slice(TO.length));
    else if (id === "keep") void acts.keep(!what.isKept);
    else if (id === "tab") tab?.(acts.address, asked.name);
    else if (id === "beside") beside?.(asked.key);
    else if (id === "rename") acts.rename();
    else if (id === "copy") acts.copy();
    else if (id === "link") void acts.link();
    else if (id === "trash") void acts.trash();
  };
  const foot = step ? undefined : footOf(asked, what);
  return (
    <Menu
      at={asked.at}
      back={() => asked.back}
      groups={groups}
      step={step}
      {...(foot && { foot })}
      isOpen={isOpen}
      onOpen={(next) => {
        onOpen(next);
        if (!next) setStep("");
      }}
      onChoose={choose}
    />
  );
}

/** So many pages of one name in one place are enough. */
const TRIES = 20;

/** What the menu does, for whoever has one of its own. */
export function usePlaceActs({ key, name, isMandate: isOne }: Pick<OnePlace, "key" | "name" | "isMandate">) {
  const space = useSpace();
  const { place, go, link } = useGoing();
  const { say, tell } = useTelling();
  const opening = useOpening();
  const address = isOne || isMandate(key) ? mandateAddress(key) : folderAddress(key);
  const above = key.split("/").slice(0, -1).join("/");
  // A file is read at an address of its own.
  const now = hereOf(place) ?? "";
  const isWithin = (one: string) => now === one || now.startsWith(`${one}/`);
  const does = async (what: () => Promise<unknown>) => {
    try {
      await what();
    } catch (error) {
      tell(whyOf(error));
    }
  };
  /** Goes along if one of the pages that moved is read now. */
  const follow = (from: string, to: string) => {
    if (isWithin(from)) go(folderAddress(to + now.slice(from.length)), "instead");
  };
  const put = (from: string, to: string) => {
    const lists = [from, to].flatMap((one) => [...touchedBy(one)]);
    return space.act<MovedPlace>("/v1/do/place.move", { key: from, to }, lists);
  };
  return {
    address,
    keep: (isKept: boolean) => does(() => space.act("/v1/do/favourite.keep", { key, keep: isKept }, [FAVOURITES])),
    rename: () => {
      go(address);
      writeTitle();
    },
    copy: () => opening.copy(key),
    link: async () => {
      const whole = new URL(link(address).href, location.origin).href;
      try {
        await navigator.clipboard.writeText(whole);
        say({ says: "The link is copied." });
      } catch {
        tell(`The browser did not allow it. The link is ${whole}`);
      }
    },
    move: (to: string) =>
      does(async () => {
        for (let turn = 1; ; turn++) {
          const goal = addressIn(to, key, turn);
          try {
            const moved = await put(key, goal);
            follow(key, goal);
            const back = async () => {
              await put(goal, key);
              // Whoever went on reading there comes along.
              const at = placeIn(location.pathname.slice(place.before.length), new URLSearchParams(location.search)) ?? "";
              if (at === goal || at.startsWith(`${goal}/`)) go(folderAddress(key + at.slice(goal.length)), "instead");
            };
            return say({ says: movedSays(name, moved), undo: () => void does(back) });
          } catch (why) {
            if (!(why instanceof Refusal) || why.code !== "exists" || turn === TRIES) throw why;
          }
        }
      }),
    trash: () =>
      does(async () => {
        const touched = touchedBy(key);
        const { pages, waits = [] } = await space.act<TurnedPlace>("/v1/do/place.trash", { key }, touched);
        const stay = waits.length ? ` ${many(waits.length, "approved page")} ${waits.length === 1 ? "stays" : "stay"} until someone says yes in Today.` : "";
        if (!pages.length) return say({ says: stay.trim() });
        const wasHere = isWithin(key) && !waits.length ? now : undefined;
        if (wasHere !== undefined) go(above ? folderAddress(above) : "/today");
        const inside = pages.filter((page) => page.key !== key).length;
        const back = async () => {
          await space.act("/v1/do/place.restore", { pages }, touched);
          if (wasHere !== undefined) go(folderAddress(wasHere));
        };
        say({ says: `${name} is in the trash${inside ? `, with ${many(inside, "page")} in it` : ""}.${stay}`, undo: () => void does(back) });
      }),
  };
}

/** So long a page may take to come. */
const LONGEST = 5_000;
/** Puts the keyboard into the title of the page that comes, with all of it marked. */
export function writeTitle(): void {
  const until = Date.now() + LONGEST;
  const look = () => {
    const title = document.querySelector<HTMLTextAreaElement>("textarea#title:not([readonly])");
    if (title) {
      title.focus();
      title.select();
    } else if (Date.now() < until) requestAnimationFrame(look);
  };
  // The menu closes first, and gives the keyboard back.
  setTimeout(look, 50);
}
