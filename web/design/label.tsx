import type { ReactNode } from "react";

import type { Tone } from "./tile.tsx";

/** A value that someone chose, or a state. Red is only for a state that is a warning. */
export function Label({ tone = "grey", children }: { tone?: Tone | "red"; children: ReactNode }) {
  return <span className={`label tone-${tone}`}>{children}</span>;
}
