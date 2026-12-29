import type { Found } from "../../client/shapes.ts";
import { Line, Lines } from "../../design/line.tsx";
import { addressOf } from "../frame/index.tsx";
import { lookOf } from "../looks.ts";
import { useGoing } from "../using.tsx";
import { parents, placeName } from "../words.ts";
import { plain } from "./plain.ts";

/** Pages that were found, each with where it lies and the line that has the words. */
export function FoundLines({ found }: { found: Found["found"] }) {
  const { link } = useGoing();
  if (!found.length) return null;
  return (
    <Lines label="What was found">
      {found.map(({ key, title, line, ...page }) => {
        const { href, onOpen } = link(addressOf(key, page));
        const lies = parents(key).map((place) => placeName(place));
        return (
          <Line
            key={key}
            look={lookOf(key, page)}
            name={<bdi>{title}</bdi>}
            href={href}
            onOpen={onOpen}
            beside={lies.length > 0 && <span className="soft small">{lies.join(" / ")}</span>}
            says={line !== null && plain(line) !== title && <p className="soft small">{plain(line)}</p>}
          />
        );
      })}
    </Lines>
  );
}
