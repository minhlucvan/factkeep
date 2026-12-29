import type { MouseEvent } from "react";

import type { Called, Found } from "../../client/shapes.ts";
import { Tile } from "../../design/tile.tsx";
import { lookOf, lookOfResult } from "../looks.ts";
import { calledOf } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { parents, placeName } from "../words.ts";
import { addressOf } from "./places.tsx";

/** The page right above this one, as people call it. People and agents stand in one list. */
export function liesIn(key: string, names: Readonly<Record<string, string>> = {}): string | undefined {
  const above = parents(key).at(-1);
  if (above === undefined) return undefined;
  return above === "agents" || above === "people" ? "Members" : (names[above] ?? placeName(above));
}

/** What was found while someone types: only the name of each page and of the one above it. */
export function Hits({ found, drafts = [], onOpen }: Pick<Found, "found" | "drafts"> & { onOpen: (open: (event: MouseEvent) => void) => (event: MouseEvent) => void }) {
  const { link } = useGoing();
  const { value: called } = useAnswer<Called>(calledOf([...new Set(found.flatMap(({ key }) => parents(key).at(-1) ?? []))]));
  if (!found.length && !drafts.length) return null;
  const all = [
    ...found.map(({ key, title, line: _, ...page }) => ({ key, title, to: addressOf(key, page), look: lookOf(key, page), lies: liesIn(key, called?.names) })),
    // A draft lies in no place. It stands with the work that made it.
    ...drafts.map(({ key, title, line: _, work, ...page }) => ({ key, title, to: addressOf(key, page), look: lookOfResult(key, page), lies: work.title })),
  ];
  return (
    <ul aria-label="What was found">
      {all.map(({ key, title, to, look, lies }) => {
        const { href, onOpen: open } = link(to);
        return (
          <li key={key}>
            <a href={href} onClick={onOpen(open)}>
              <Tile look={look} />
              <span>
                <bdi>{title}</bdi>
                {lies !== undefined && (
                  <small>
                    in <bdi>{lies}</bdi>
                  </small>
                )}
              </span>
            </a>
          </li>
        );
      })}
    </ul>
  );
}
