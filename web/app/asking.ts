import { useSyncExternalStore } from "react";

import { Watchers } from "../client/watchers.ts";

/** The open page, while a person can ask something under it. */
export type Askable = {
  title: string;
  /** Puts these words into its box, behind what stands there, and gives it the keyboard. Nothing is sent. */
  take: (words: string) => void;
};

const watchers = new Watchers();
const CHANGED = "askable";
let open: Askable | undefined;

/** The page says that its box is there. What comes back takes it out again. */
export function offer(page: Askable): () => void {
  open = page;
  watchers.tell(CHANGED);
  return () => {
    if (open !== page) return;
    open = undefined;
    watchers.tell(CHANGED);
  };
}
export const askable = (): Askable | undefined => open;

const watch = (tell: () => void) => watchers.add(CHANGED, tell);
/** The page that takes a question now, or nothing. */
export const useAskable = (): Askable | undefined => useSyncExternalStore(watch, askable);

export const joined = (before: string, words: string): string => [before.trim(), words.trim()].filter(Boolean).join(" ");
