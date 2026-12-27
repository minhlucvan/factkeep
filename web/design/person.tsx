import type { ReactNode } from "react";

import { Sign } from "./signs.tsx";

/** Someone in a space, and what they do there. Only agents have a colour. */
export function Person({ name, does, isAgent = false, onOpen }: { name: string; does?: string; isAgent?: boolean; onOpen: () => void }) {
  return (
    <button type="button" className={`person${isAgent ? " agent" : ""}`} onClick={onOpen}>
      <Sign name={isAgent ? "agent" : "person"} />
      <span>{name}</span>
      {isAgent && <span className="unseen">, agent,</span>}
      {does && <span className="soft">{does}</span>}
    </button>
  );
}

export function People({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="people" role="group" aria-label={label}>
      {children}
    </div>
  );
}
