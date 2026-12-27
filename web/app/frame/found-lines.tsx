import type { MouseEvent } from "react";

import type { Found } from "../../client/shapes.ts";
import { Line, Lines } from "../../design/line.tsx";
import { lookOf } from "../looks.ts";
import { useGoing } from "../using.tsx";
import { parents, placeName } from "../words.ts";
import { addressOf } from "./places.tsx";

/** Pages that were found, each with where it lies and the line that has the words. While someone types, a list `isShort`: it
 * says only where each lies. */
export function FoundLines({ found, isShort = false, onOpen = (open) => open }: { found: Found["found"]; isShort?: boolean; onOpen?: (open: (event: MouseEvent) => void) => (event: MouseEvent) => void }) {
  const { link } = useGoing();
  if (!found.length) return null;
  return (
    <Lines label="What was found">
      {found.map(({ key, title, line, ...page }) => {
        const { href, onOpen: open } = link(addressOf(key, page));
        const lies = parents(key).map((place) => placeName(place));
        return (
          <Line
            key={key}
            look={lookOf(key, page)}
            name={<bdi>{title}</bdi>}
            href={href}
            onOpen={onOpen(open)}
            beside={!isShort && lies.length > 0 && <span className="soft small">{lies.join(" / ")}</span>}
            says={isShort ? lies.length > 0 && <p className="soft small">{`in ${lies.join(" / ")}`}</p> : line !== null && line !== title && <p className="soft small">{line}</p>}
          />
        );
      })}
    </Lines>
  );
}
