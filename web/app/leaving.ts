import type { Space } from "../client/space.ts";

/** Has the browser ask before the tab closes or loads anew, as long as something is not saved. */
export function asksToLeave(space: Pick<Space, "saved">): () => void {
  const ask = (event: BeforeUnloadEvent) => {
    if (space.saved !== "all") event.preventDefault();
  };
  addEventListener("beforeunload", ask);
  return () => removeEventListener("beforeunload", ask);
}
