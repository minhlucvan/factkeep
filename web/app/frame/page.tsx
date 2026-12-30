import { Fragment, useContext, useEffect, type ReactNode } from "react";

import { SignButton } from "../../design/button.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { useGoing } from "../using.tsx";
import { SideContext } from "./side.tsx";
import { says } from "../key-names.ts";
import { useIsWriting } from "../keys.ts";
import { useTabName } from "./tab-strip.tsx";
import { Saved } from "./tools.tsx";

/** One part of the way to a page. The last one is the page itself, and has no address. */
export type Step = { name: string; to?: string };

type Own = {
  look: Look;
  title: string;
  /** The title at the end of the way, if that is a whole sentence. */
  short?: string;
  /** Stands in the place of the title, where someone still writes that. */
  heading?: ReactNode;
  /** Where it stands, from the first place down. Without one it is only the title. */
  way?: readonly Step[];
  /** Stands at the end of the bar: `Star`, `Versions` and `PageMenu`, in this order. */
  tools?: ReactNode;
  /** Stands beside the page, and over it where there is less room. */
  side?: ReactNode;
  /** Stands in the place of the large tile, where someone may choose another one. */
  tile?: ReactNode;
  /** The picture above the page, with what changes it. */
  cover?: ReactNode;
  /** Stands above the title: `Adds`. */
  adds?: ReactNode;
  /** A table or a list needs more room than a text. */
  isWide?: boolean;
  /** A text with a table or tasks in it needs a little more than one without. */
  isMid?: boolean;
  /** The font of the page, if it is not that of the app. */
  font?: "serif" | "mono" | undefined;
  isSmall?: boolean | undefined;
  /** Only what stands in it, from side to side, without the tile and the title. */
  isBare?: boolean;
  children: ReactNode;
};

/** The bar and one page below it. */
export function Page({ look, title, short = title, heading, way = [], tools, side, tile, cover, adds, isWide = false, isMid = false, font, isSmall = false, isBare = false, children }: Own) {
  useEffect(() => {
    document.title = `${short} · Factkeep`;
  }, [short]);
  useTabName(short, look.sign);
  const { isShown, isAbove, turn, button, hasKeys, showKeys } = useContext(SideContext);
  const { link } = useGoing();
  const isWriting = useIsWriting();
  return (
    <>
      <div id="bar" inert={isAbove}>
        <SignButton ref={button} sign="side" name="Show or hide the list of pages" aria-controls="side" aria-expanded={isShown} {...says("side")} onClick={turn} />
        <SignButton sign="back" name="Back" onClick={() => history.back()} />
        <SignButton sign="forward" name="Forward" onClick={() => history.forward()} />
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
            {short}
          </span>
        </nav>
        {isWriting && <span id="writing">Writing. Esc when done</span>}
        <Saved />
        {tools}
        <SignButton sign="keys" name="Keys" aria-pressed={hasKeys} {...says("keys")} onClick={() => showKeys(!hasKeys)} />
      </div>
      <div id="scroll" tabIndex={-1} inert={isAbove}>
        {cover && <div className="cover">{cover}</div>}
        <div id="page" className={[isBare && "bare", isWide && "wide", isMid && "mid", font, isSmall && "small"].filter(Boolean).join(" ") || undefined}>
          {!isBare && (
            <>
              {tile ?? <Tile look={look} isLarge />}
              <div className="adds">{adds}</div>
              {heading ?? (
                <h1 id="title">
                  <bdi>{title}</bdi>
                </h1>
              )}
            </>
          )}
          {children}
        </div>
      </div>
      {side}
    </>
  );
}
