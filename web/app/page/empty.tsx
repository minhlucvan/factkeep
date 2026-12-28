import { useEffect } from "react";

import type { StoredThere } from "../../client/shapes.ts";
import { storedAt } from "../questions.ts";
import { Waiting } from "../frame/index.tsx";
import { useAnswer, useGoing } from "../using.tsx";

/** What a place without a page is: free, taken by something else, such as a fact that a program stored, or nobody can
 * tell yet. */
export type Empty = "free" | "taken" | "unknown";
export const emptyBy = (stored: StoredThere | undefined): Empty => (!stored ? "unknown" : stored.records[0] ? "taken" : "free");

/** Asks what stands there, as the server says of a fact too that there is no page. */
export function useEmpty(place: string | null): { empty: Empty; why: unknown } {
  const { value, why } = useAnswer<StoredThere>(place === null ? null : storedAt(place));
  return { empty: emptyBy(value), why };
}

/** What stands at an address without a page, for whoever cannot begin one there. */
export function NoPage({ place, empty, why }: { place: string; empty: Empty; why: unknown }) {
  if (empty === "unknown") return <Waiting why={why} />;
  if (empty === "taken") return <ToWhatIsThere address={`/w/${place}`} />;
  return <p className="soft">There is no page here.</p>;
}

export function ToWhatIsThere({ address, isAtOnce = false }: { address: string; isAtOnce?: boolean }) {
  const { go, link } = useGoing();
  const { href, onOpen } = link(address);
  // The way back does not stop at a place that only leads on.
  useEffect(() => {
    if (isAtOnce) go(address, "instead");
  }, [isAtOnce, address, go]);
  return (
    <p>
      <a href={href} onClick={onOpen}>
        Open what stands here
      </a>
    </p>
  );
}
