import type { MouseEvent, ReactNode } from "react";

import { Sign } from "./signs.tsx";
import { Tile, type Look } from "./tile.tsx";

type Own = {
  look: Look;
  name: string;
  href: string;
  onOpen: (event: MouseEvent) => void;
  /** The page that is open now. */
  isHere?: boolean;
  /** Only some people see it. */
  isClosed?: boolean;
  /** What it works on now. */
  works?: string | undefined;
  /** How far below the first ones it stands. */
  depth?: number;
  /** Whether the pages inside are shown. Left out if there are none. */
  inside?: { isShown: boolean; onTurn: () => void } | undefined;
  /** Alt and an arrow key put it in another place. */
  isMovable?: boolean;
  /** Its buttons, for what one can do with it and for a new page in it. */
  more?: ReactNode;
  /** A right click, or the key for that, opens the same as the dots. */
  onMenu?: (event: MouseEvent<HTMLElement>) => void;
  /** What it says to a program that reads the page, such as which command goes there. */
  tells?: { "data-command": string } | undefined;
};

/** The room before a name that stands so far below the first ones. */
export const Deep = ({ depth }: { depth: number }) => Array.from({ length: depth }, (_, at) => <span key={at} className="deep" />);

/** Where a page would stand if it were let go now. The item around it holds it. */
export const DropLine = ({ isAfter }: { isAfter: boolean }) => <span className={isAfter ? "drop-line after" : "drop-line"} aria-hidden="true" />;

/** One page in the list at the side. */
export function Row({ look, name, href, onOpen, isHere = false, isClosed = false, works, depth = 0, inside, isMovable = false, more, onMenu, tells }: Own) {
  return (
    <div className={isHere ? "row on" : "row"} onContextMenu={onMenu}>
      <Deep depth={depth} />
      {inside ? (
        <button type="button" className={inside.isShown ? "tw open" : "tw"} aria-expanded={inside.isShown} aria-label={`Pages in ${name}`} onClick={inside.onTurn}>
          <Sign name="open" />
        </button>
      ) : (
        <span className="tw none" />
      )}
      <a className="go" {...tells} href={href} aria-current={isHere ? "page" : undefined} aria-keyshortcuts={isMovable ? "Alt+ArrowUp Alt+ArrowDown" : undefined} onClick={onOpen}>
        <Tile look={look} />
        <span title={name}>{name}</span>
        {isClosed && (
          <span className="lk">
            <Sign name="lock" />
            <i className="unseen">, only for some people</i>
          </span>
        )}
        {works && (
          <span className="works" title={works}>
            <i className="unseen">, {works}</i>
          </span>
        )}
      </a>
      {more}
    </div>
  );
}
