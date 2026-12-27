import { useContext, useEffect, type ReactNode } from "react";

import { SignButton } from "../../design/button.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { useGoing } from "../using.tsx";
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
  /** A table or a list needs more room than a text. */
  isWide?: boolean;
  children: ReactNode;
};

/** The bar and one page below it. */
export function Page({ look, title, heading, way = [], isWide = false, children }: Own) {
  useEffect(() => {
    document.title = `${title} · Factkeep`;
  }, [title]);
  const { isShown, isAbove, turn, button } = useContext(SideContext);
  const { link } = useGoing();
  return (
    <>
      <header id="top" inert={isAbove}>
        <SignButton ref={button} sign="side" name="Menu" aria-controls="side" aria-expanded={isShown} onClick={turn} />
        <nav className="way" aria-label="Where you are">
          <ol>
            {way.map(({ name, to = "" }) => {
              const { href, onOpen } = link(to);
              return (
                <li key={to}>
                  <a href={href} title={name} onClick={onOpen}>
                    {name}
                  </a>
                </li>
              );
            })}
            <li>
              <span aria-current="page" title={title}>
                {title}
              </span>
            </li>
          </ol>
        </nav>
      </header>
      <main id="main" tabIndex={-1} inert={isAbove}>
        <div className={isWide ? "page wide" : "page"}>
          <Tile look={look} isLarge />
          {heading ?? (
            <h1>
              <bdi>{title}</bdi>
            </h1>
          )}
          {children}
        </div>
      </main>
    </>
  );
}

/** What stands there until the first answer is here. */
export function Waiting({ why }: { why: unknown }) {
  return why === undefined ? <p className="soft opening">Opening…</p> : <p role="alert">{whyOf(why)}</p>;
}
