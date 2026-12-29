import type { MouseEvent } from "react";

import { addressOf } from "../frame/index.tsx";
import { folderAddress, isKey, placeIn } from "../questions.ts";
import { useGoing, type Place } from "../using.tsx";

const NAME = "beside";

/** The page that an address opens beside the one it leads to, and all else that it says. */
export function besideIn(query: URLSearchParams): { beside: string | undefined; rest: URLSearchParams } {
  const rest = new URLSearchParams(query);
  const beside = rest.get(NAME);
  rest.delete(NAME);
  return { beside: beside && isKey(beside) ? beside : undefined, rest };
}

/** This address with that page beside it, or with none. Only a page can have another one beside it. */
export function withBeside({ path, query }: Place, beside: string | undefined): string | undefined {
  const here = placeIn(path, query);
  if (!here) return undefined;
  const rest = [...besideIn(query).rest].filter(([name]) => name !== "in");
  return folderAddress(here, beside === undefined ? rest : [...rest, [NAME, beside]]);
}

/** Where the keyboard was when the page beside opened. It goes back there. */
export const opener: { now?: HTMLElement | undefined } = {};

/** The way to a row: beside its table. A new tab gets the page itself. */
export function useWayToRow(): (row: { key: string; opens: boolean }) => { href: string; onOpen: (event: MouseEvent) => void } {
  const { place, link } = useGoing();
  return (row) => {
    const own = link(addressOf(row.key, row));
    const to = row.opens ? withBeside(place, row.key) : undefined;
    if (to === undefined) return own;
    // The way back closes it, however many rows somebody looked at.
    const { onOpen } = link(to, besideIn(place.query).beside === undefined ? "beside" : "instead");
    return {
      href: own.href,
      onOpen: (event) => {
        opener.now = event.currentTarget as HTMLElement;
        onOpen(event);
      },
    };
  };
}
