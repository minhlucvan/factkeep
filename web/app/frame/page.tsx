import { Fragment, useContext, useEffect, type ReactNode } from "react";

import { SignButton } from "../../design/button.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { useGoing } from "../using.tsx";
import { SideContext } from "./side.tsx";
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
  /** Stands in the place of the large tile, where someone may choose another one. */
  tile?: ReactNode;
  /** The picture above the page, with what changes it. */
  cover?: ReactNode;
  /** Stands above the title: `Adds`. */
  adds?: ReactNode;
  /** A table or a list needs more room than a text. */
  isWide?: boolean;
  /** The font of the page, if it is not that of the app. */
  font?: "serif" | "mono" | undefined;
  isSmall?: boolean | undefined;
  children: ReactNode;
};

/** Shows or hides the list at the side, from the bar of a page. */
export function SideButton() {
  const { isShown, turn, button } = useContext(SideContext);
  return <SignButton ref={button} sign="side" name="Show or hide the list of pages" aria-controls="side" aria-expanded={isShown} onClick={turn} />;
}
/** Whether the list lies above the page, so that nobody can press what is below it. */
export const useIsBehind = (): boolean => useContext(SideContext).isAbove;

/** The bar and one page below it. */
export function Page({ look, title, short = title, heading, way = [], tools, tile, cover, adds, isWide = false, font, isSmall = false, children }: Own) {
  useEffect(() => {
    document.title = `${title} · Factkeep`;
  }, [title]);
  const isAbove = useIsBehind();
  const { link } = useGoing();
  return (
    <>
      <div id="bar" inert={isAbove}>
        <SideButton />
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
        <Saved />
        {tools}
      </div>
      <div id="scroll" tabIndex={-1} inert={isAbove}>
        {cover && <div className="cover">{cover}</div>}
        <div id="page" className={[isWide && "wide", font, isSmall && "small"].filter(Boolean).join(" ") || undefined}>
          {tile ?? <Tile look={look} isLarge />}
          <div className="adds">{adds}</div>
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
