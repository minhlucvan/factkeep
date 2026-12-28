import type { MouseEvent, ReactNode } from "react";

import { useGoing } from "../using.tsx";
import { ago, wholeTime } from "../words.ts";

export const When = ({ at }: { at: string }) => (
  <time dateTime={at} title={wholeTime(Date.parse(at))}>
    {ago(Date.parse(at), Date.now())}
  </time>
);

/** A link to an address of this space. */
export function To({ to, children }: { to: string; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a href={href} onClick={(event: MouseEvent) => onOpen(event)}>
      {children}
    </a>
  );
}

/** One version as it is stored, with all that stands beside it. */
export const storedAddress = (key: string, version?: number): string => `/w/${key}${version ? `?v=${version}&stored=1` : ""}`;
