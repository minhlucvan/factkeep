import type { MouseEvent, ReactNode } from "react";

import { Tile, type Look } from "./tile.tsx";

type Own = {
  look: Look;
  /** Stands instead of the sign, such as the face of who did it. */
  face?: ReactNode;
  name: ReactNode;
  href: string;
  onOpen: (event: MouseEvent) => void;
  /** Stands behind the name: a label, a state, something to press. */
  beside?: ReactNode;
  /** Stands below it. */
  says?: ReactNode;
};

/** One of several things below each other, such as a person or a page that was found. All of it can be pressed. */
export function Line({ look, face, name, href, onOpen, beside, says }: Own) {
  return (
    <li>
      {face || <Tile look={look} />}
      <div className="t">
        <div className="a">
          <b>
            <a href={href} onClick={onOpen}>
              {name}
            </a>
          </b>
          {beside}
        </div>
        {says}
      </div>
    </li>
  );
}

export function Lines({ label, children }: { label: string; children: ReactNode }) {
  return (
    <ul data-list="" className="lst" aria-label={label}>
      {children}
    </ul>
  );
}
