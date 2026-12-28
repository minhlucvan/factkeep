import type { MouseEvent, ReactNode } from "react";

import { Sign } from "./signs.tsx";

/** Someone in a space, and what they do there. Only agents have a colour. */
export function Person({ name, does, isAgent = false, href, onOpen }: { name: string; does?: string; isAgent?: boolean; href: string; onOpen: (event: MouseEvent) => void }) {
  return (
    <li>
      <a className={`person${isAgent ? " agent" : ""}`} href={href} onClick={onOpen}>
        <Sign name={isAgent ? "agent" : "person"} />
        <bdi>{name}</bdi>
        {isAgent && <span className="unseen">, agent,</span>} {does && <span className="soft">{does}</span>}
      </a>
    </li>
  );
}

/** `all` leads to the list of everyone. */
export function People({ label, children, all }: { label: string; children: ReactNode; all: { name: string; href: string; onOpen: (event: MouseEvent) => void } }) {
  return (
    <ul className="people" aria-label={label}>
      {children}
      <li>
        <a className="person all" href={all.href} onClick={all.onOpen}>
          {all.name}
        </a>
      </li>
    </ul>
  );
}
