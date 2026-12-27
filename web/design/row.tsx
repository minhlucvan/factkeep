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
  /** Something to press at the end, such as "New page inside". */
  action?: ReactNode;
};

/** The room before a name that stands so far below the first ones. */
export const Deep = ({ depth }: { depth: number }) => Array.from({ length: depth }, (_, at) => <span key={at} className="deep" />);

/** One page in the list at the side. */
export function Row({ look, name, href, onOpen, isHere = false, isClosed = false, depth = 0, inside, isFlat = false, action }: Own) {
  return (
    <div className={`row${isHere ? " here" : ""}`}>
      <Deep depth={depth} />
      {inside ? (
        <button type="button" className="turn" aria-expanded={inside.isShown} aria-label={`Pages in ${name}`} onClick={inside.onTurn}>
          <Sign name="open" />
        </button>
      ) : (
        !isFlat && <span className="turn" />
      )}
      <a className={isFlat ? "flat" : undefined} href={href} aria-current={isHere ? "page" : undefined} onClick={onOpen}>
        <Tile look={look} />
        <span className="name" title={name}>
          {name}
        </span>
        {isClosed && (
          <>
            <Sign name="lock" />
            <span className="unseen">, only for some people</span>
          </>
        )}
      </a>
      {action}
    </div>
  );
}
