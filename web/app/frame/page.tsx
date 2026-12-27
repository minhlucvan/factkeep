import { Fragment, useCallback, useContext, useEffect, useState, useSyncExternalStore, type ReactNode } from "react";

import type { Favourites } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { FAVOURITES } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { SideContext } from "./side.tsx";

/** One part of the way to a page. The last one is the page itself, and has no address. */
export type Step = { name: string; to?: string };

type Own = {
  look: Look;
  title: string;
  /** Stands in the place of the title, where someone still writes that. */
  heading?: ReactNode;
  /** Where it stands, from the first place down. Without one it is only the title. */
  way?: readonly Step[];
  /** The address of the page or folder, if this person can keep it at hand. */
  keeps?: string;
  /** A table or a list needs more room than a text. */
  isWide?: boolean;
  children: ReactNode;
};

/** The bar and one page below it. */
export function Page({ look, title, heading, way = [], keeps, isWide = false, children }: Own) {
  useEffect(() => {
    document.title = `${title} · Factkeep`;
  }, [title]);
  const { isShown, isAbove, turn, button } = useContext(SideContext);
  const { link } = useGoing();
  return (
    <>
      <div id="bar" inert={isAbove}>
        <SignButton ref={button} sign="side" name="Show or hide the list of pages" aria-controls="side" aria-expanded={isShown} onClick={turn} />
        <nav className="crumbs" aria-label="Where you are">
          {way.map(({ name, to = "" }) => {
            const { href, onOpen } = link(to);
            return (
              <Fragment key={to}>
                <a href={href} title={name} onClick={onOpen}>
                  {name}
                </a>
                <span aria-hidden="true">/</span>
              </Fragment>
            );
          })}
          <span aria-current="page" title={title}>
            {title}
          </span>
        </nav>
        <Saved />
        {keeps === undefined ? <span className="ib" /> : <Star key={keeps} place={keeps} />}
        {/* The room of the versions and of "···". They come with the page itself. */}
        <span className="ib" />
        <span className="ib" />
      </div>
      <div id="scroll" tabIndex={-1} inert={isAbove}>
        <div id="page" className={isWide ? "wide" : undefined}>
          <Tile look={look} isLarge />
          {/* The room of "Add a cover" and "Add a property". They come when a page can be written in the app. */}
          <div className="adds" />
          {heading ?? (
            <h1 id="title">
              <bdi>{title}</bdi>
            </h1>
          )}
          {children}
        </div>
      </div>
    </>
  );
}

const SAVED = { all: "Saved", "on its way": "Saving…", "not all": "" } as const;
/** It says "Saved" only as long as that is so. */
function Saved() {
  const space = useSpace();
  const now = useSyncExternalStore(
    useCallback((tell: () => void) => space.watchSaved(tell), [space]),
    () => space.saved,
  );
  return <span id="saved">{SAVED[now]}</span>;
}

/** Keeps this page at hand at the side, for this person alone. */
function Star({ place }: { place: string }) {
  const space = useSpace();
  const { tell } = useTelling();
  const { value, why } = useAnswer<Favourites>(FAVOURITES);
  const [isSending, setSending] = useState(false);
  const isKept = value?.favourites.some(({ key }) => key === place) ?? false;
  const turn = async () => {
    // It stays a button that can be reached, so the keyboard does not get lost.
    if (!value || isSending) return;
    setSending(true);
    try {
      await space.act("/v1/do/favourite.keep", { key: place, keep: !isKept }, [FAVOURITES]);
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  // Only a person has pages at hand.
  if (!value && why) return <span className="ib" />;
  return <SignButton sign="star" name="Favourite" aria-pressed={isKept} aria-disabled={!value} onClick={() => void turn()} />;
}

/** What stands there until the first answer is here. */
export function Waiting({ why }: { why: unknown }) {
  return why === undefined ? <p className="soft opening">Opening…</p> : <p role="alert">{whyOf(why)}</p>;
}
