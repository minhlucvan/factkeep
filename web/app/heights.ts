import { useEffect } from "react";

import { changeHistory } from "./history.ts";

/** What moves in the frame. It takes the keyboard on a new page, so that its keys move the page. */
const page = (): HTMLElement | null => document.getElementById("scroll");
export const toPage = (): void => page()?.focus({ preventScroll: true });

type State = { id: string; top?: number };
const stateNow = (): State | null => (typeof history.state?.id === "string" ? (history.state as State) : null);
/** So long a page may take to come before nobody holds its height any more. */
const LONGEST = 5_000;

/** Does it again each time something comes into `grows`. It ends when someone moves something in `where` themself, or when
 * nobody waits any more. Gives what ends it. */
export function hold(grows: Element | null, go: () => void, where: Pick<EventTarget, "addEventListener" | "removeEventListener"> = globalThis): () => void {
  const sizes = new ResizeObserver(go);
  // Whoever moves it themself has the last word. The cursor can come into the text without a key or a press.
  const own = ["wheel", "touchmove", "keydown", "pointerdown", "focusin"];
  const stop = () => {
    sizes.disconnect();
    clearTimeout(timer);
    for (const name of own) where.removeEventListener(name, stop, { capture: true });
  };
  const timer = setTimeout(stop, LONGEST);
  for (const name of own) where.addEventListener(name, stop, { capture: true, passive: true });
  if (grows) sizes.observe(grows);
  return stop;
}

/** How far down each page was when someone left it. The browser keeps that only for a whole window, and in the design only
 * the page moves. The way back leads there again, also after a reload and from a page outside of this app. */
export class Heights {
  #tops = new Map<string, number>();
  #next = 0;
  #stop: () => void = () => undefined;

  /** The state of a new entry in the history. */
  fresh(): State {
    this.#next += 1;
    return { id: `${performance.timeOrigin}-${this.#next}` };
  }

  /** Someone leaves this entry now, and the browser may not have told yet that they moved it. */
  keep(): void {
    const now = stateNow();
    const box = page();
    if (now && box) this.#tops.set(now.id, box.scrollTop);
  }

  /** Something else says now where the page stands, such as an address with a heading in it. */
  letGo(): void {
    this.#stop();
  }

  /** Goes to the top of a page that is new. */
  begin(): void {
    this.#stop();
    page()?.scrollTo(0, 0);
  }

  /** Goes where this entry was, and holds that place while the rest of the page comes. The page can still be too short, and
   * what comes in above later would make the browser move on, so that the same rows stay in sight. */
  back(): void {
    this.#stop();
    const now = stateNow();
    const top = now ? (this.#tops.get(now.id) ?? now.top ?? 0) : 0;
    const box = page();
    if (!box) return;
    box.scrollTop = top;
    // At the top nothing can come in above.
    if (top === 0) return;
    const go = () => void (box.scrollTop = top);
    this.#stop = hold(box.firstElementChild, go);
  }

  /** Keeps the heights as long as the app is there. Gives what ends that. */
  watch(): () => void {
    if (!stateNow()) changeHistory("replaceState", this.fresh());
    const moved = ({ target }: Event) => {
      const now = stateNow();
      if (now && target === page()) this.#tops.set(now.id, page()?.scrollTop ?? 0);
    };
    const leave = () => {
      const now = stateNow();
      if (now) changeHistory("replaceState", { ...now, top: this.#tops.get(now.id) ?? now.top ?? 0 });
    };
    document.addEventListener("scroll", moved, { capture: true, passive: true });
    addEventListener("pagehide", leave);
    return () => {
      document.removeEventListener("scroll", moved, { capture: true });
      removeEventListener("pagehide", leave);
      this.#stop();
    };
  }
}

const heights = new Heights();
/** Whoever moves the page to a place in it calls this first, or the way back would hold the old place. */
export const letGo = (): void => heights.letGo();
export function useHeights(): Heights {
  useEffect(() => {
    const end = heights.watch();
    heights.back();
    return end;
  }, []);
  return heights;
}
