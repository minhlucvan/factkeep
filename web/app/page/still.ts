import { useState } from "react";

import type { Page } from "../../client/shapes.ts";

/** What to tell a person who reads this page, if the one that came would move the text under them. */
export function movesText(shown: Page, came: Page): string | undefined {
  if (shown.key !== came.key || shown.trashed || came.trashed) return undefined;
  if (shown.version !== came.version) return "There is a newer version.";
  return JSON.stringify(shown.doc) === JSON.stringify(came.doc) ? undefined : "Something that this page rests on changed.";
}

/** The page as this person reads it. What others change waits until they ask for it. Whoever writes has it at once: their
 * text knows how to take it. `asked` is the version that the address names. */
export function useStill(came: Page | undefined, asked: number | undefined): { page: Page | undefined; waits?: string; show: () => void } {
  const [shown, setShown] = useState({ page: came, asked });
  const show = () => setShown({ page: came, asked });
  const reads = came && (!came.writes || came.frame.locked === true || !came.doc);
  const waits = reads && shown.page && shown.asked === asked ? movesText(shown.page, came) : undefined;
  if (waits) return { page: shown.page, waits, show };
  if (shown.page !== came || shown.asked !== asked) show();
  return { page: came, show };
}
