import type { ReactNode } from "react";

import { useGoing } from "../using.tsx";

export type Goes = { onGo: () => void };

/** Leads to a page, and closes the window. */
export function Way({ to, onGo, children }: Goes & { to: string; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a
      className="button line"
      href={href}
      onClick={(event) => {
        onOpen(event);
        // In another tab, this one stays as it is.
        if (event.defaultPrevented) onGo();
      }}
    >
      {children}
    </a>
  );
}
