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
  /** How far below the first ones it stands. */
  depth?: number;
  /** Whether the pages inside are shown. Left out if there are none. */
  inside?: { isShown: boolean; onTurn: () => void } | undefined;
  /** The row begins at the edge, because none beside it has pages inside. */
  isFlat?: boolean;
  /** Alt and an arrow key put it in another place. */
  isMovable?: boolean;
  /** The button for what one can do with it. */
  more?: ReactNode;
};

/** The room before a name that stands so far below the first ones. */
export const Deep = ({ depth }: { depth: number }) => Array.from({ length: depth }, (_, at) => <span key={at} className="deep" />);

/** Where a page would stand if it were let go now. The item around it holds it. */
export const DropLine = ({ isAfter }: { isAfter: boolean }) => <span className={isAfter ? "drop-line after" : "drop-line"} aria-hidden="true" />;

/** One page in the list at the side. */
export function Row({ look, name, href, onOpen, isHere = false, isClosed = false, depth = 0, inside, isFlat = false, isMovable = false, more }: Own) {
  return (
    <div className={isHere ? "row on" : "row"}>
      <Deep depth={depth} />
      {inside ? (
        <button type="button" className={inside.isShown ? "tw open" : "tw"} aria-expanded={inside.isShown} aria-label={`Pages in ${name}`} onClick={inside.onTurn}>
          <Sign name="open" />
        </button>
      ) : (
        !isFlat && <span className="tw none" />
      )}
      <a className={isFlat ? "go flat" : "go"} href={href} aria-current={isHere ? "page" : undefined} aria-keyshortcuts={isMovable ? "Alt+ArrowUp Alt+ArrowDown" : undefined} onClick={onOpen}>
        <Tile look={look} />
        <span title={name}>{name}</span>
        {isClosed && (
          <span className="lk">
            <Sign name="lock" />
            <i className="unseen">, only for some people</i>
          </span>
        )}
      </a>
      {/* The second room is for "+", which comes when a page can be written in the app. */}
      {!isFlat && (
        <>
          {more ?? <span className="ad" />}
          <span className="ad" />
        </>
      )}
    </div>
  );
}
