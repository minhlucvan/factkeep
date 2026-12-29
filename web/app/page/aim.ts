import { useEffect } from "react";

import { letGo } from "../heights.ts";
import { useGoing } from "../using.tsx";

/** The place in a page that an address names behind its `#`. Not every `%` there stands for a sign. */
export function aimOf(hash: string): string | undefined {
  const words = hash.replace(/^#/, "");
  try {
    return decodeURIComponent(words) || undefined;
  } catch {
    return words;
  }
}

const simple = (words: string): string => words.normalize("NFC").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
/** Programs write a heading in an address in more than one way. */
export const isSameHeading = (heading: string, words: string): boolean => simple(words) !== "" && simple(heading) === simple(words);

/** So long a part of the page may take to come. */
export const LONGEST = 5_000;
export const OWN = ["wheel", "pointerdown", "keydown", "touchmove"] as const;
/** The entries of the history that led to their place already. The way back leads to the height of then. */
const reached = new Set<unknown>();
const entry = (): unknown => history.state?.id;
/** Whether this entry of the history led to its place already. */
export const wasReached = (): boolean => reached.has(entry());
export const reach = (): void => void reached.add(entry());

/** Goes to the heading or the comment that the address names, with the keyboard. If there is none, the page stays where
 * it begins. `isReady` says that the text stands there as it stays. */
export function useAim(isReady: boolean): void {
  const { place } = useGoing();
  useEffect(() => {
    const aim = aimOf(location.hash);
    if (!aim || !isReady || wasReached()) return;
    const page = document.getElementById("page") ?? document.body;
    const look = () => {
      const found = comment(aim) ?? heading(aim);
      if (!found) return;
      stop();
      reach();
      to(found);
    };
    const comes = new MutationObserver(look);
    // Whoever moves the page themself has the last word.
    const stop = () => {
      comes.disconnect();
      clearTimeout(first);
      clearTimeout(last);
      for (const name of OWN) removeEventListener(name, stop);
    };
    // Whoever led here gives the keyboard to the page first.
    const first = setTimeout(() => {
      comes.observe(page, { childList: true, subtree: true });
      look();
    });
    const last = setTimeout(() => stop(), LONGEST);
    for (const name of OWN) addEventListener(name, stop, { passive: true });
    return stop;
  }, [place, isReady]);
}

const comment = (aim: string): HTMLElement | undefined => [...document.querySelectorAll<HTMLElement>("[aria-label='Comments'] [id]")].find(({ id }) => id === aim);
const headings = (): HTMLElement[] => [...document.querySelectorAll<HTMLElement>("#doc :is(h1, h2, h3, h4, h5, h6)")].filter((one) => !one.closest("[data-part]"));
const heading = (aim: string): HTMLElement | undefined => headings().find(({ textContent }) => isSameHeading(textContent, aim));

/** Goes to the heading with these words, with the keyboard. `nth` tells it from those before it with the same words. */
export function toHeading(words: string, nth: number): void {
  const found = headings().filter(({ textContent }) => textContent.trim() === words)[nth];
  if (found) to(found);
}

/** Asks for the tab of the page in which a place stands. Whoever draws the tabs answers. */
export const REVEAL = "factkeep-reveal";
/** Asks the text to take the cursor where it begins. The browser would put it into the first heading. */
export const BEGIN = "factkeep-begin";

/** Opens every closed part that this stands in, and its tab. */
export function reveal(found: HTMLElement): void {
  found.dispatchEvent(new CustomEvent(REVEAL, { bubbles: true }));
  for (let part = found.parentElement; part; part = part.parentElement) {
    if (part instanceof HTMLDetailsElement) part.open = true;
    if (part.matches("[data-type=details]")) part.querySelector<HTMLElement>(":scope > [aria-expanded=false]")?.click();
  }
}

function to(found: HTMLElement): void {
  reveal(found);
  const text = found.closest<HTMLElement>("[contenteditable=true]");
  if (text) {
    // In a text to write in, the cursor goes there.
    text.focus({ preventScroll: true });
    getSelection()?.collapse(found, 0);
  } else {
    found.tabIndex = -1;
    found.focus({ preventScroll: true });
  }
  // The way back may still hold the height of then.
  letGo();
  found.scrollIntoView({ block: text || found.matches("h1, h2, h3, h4, h5, h6") ? "start" : "center" });
}
