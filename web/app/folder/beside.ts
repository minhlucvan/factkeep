import type { MouseEvent } from "react";

import { besideIn, withBeside } from "../beside.ts";
import { addressOf } from "../frame/index.tsx";
import { useGoing } from "../using.tsx";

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
