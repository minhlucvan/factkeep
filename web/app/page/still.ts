import { useState } from "react";

import type { Page } from "../../client/shapes.ts";

/** Whether this person can only read it. The text of someone who writes knows how to take what others change, and whoever
 * locks their own page just wrote what comes. */
const isRead = (page: Page): boolean => !page.writes || page.frame.locked === true || !page.doc;

/** What to tell a person who reads this page, if the one that came would move the text under them. */
export function movesText(shown: Page, came: Page): string | undefined {
  if (!isRead(came) || !isRead(shown)) return undefined;
  if (shown.key !== came.key || shown.trashed || came.trashed) return undefined;
  if (shown.version !== came.version) return "There is a newer version.";
  return JSON.stringify(shown.doc) === JSON.stringify(came.doc) ? undefined : "Something that this page rests on changed.";
}

/** The page as this person reads it. What others change waits until they ask for it. Whoever writes has it at once: their
 * text knows how to take it. `asked` is the version that the address names. */
export function useStill(came: Page | undefined, asked: number | undefined): { page: Page | undefined; waits?: string; show: () => void } {
  const [shown, setShown] = useState({ page: came, asked });
  const show = () => setShown({ page: came, asked });
  const waits = came && shown.page && shown.asked === asked ? movesText(shown.page, came) : undefined;
  if (waits) return { page: shown.page, waits, show };
  if (shown.page !== came || shown.asked !== asked) show();
  return { page: came, show };
}
