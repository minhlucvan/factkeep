/** What a person decided. `send` gives it to the server, at once and whole if the page closes, and `back` takes it off the
 * screen again. */
export type Held = { send: (isLeaving: boolean) => void; back: () => void };

/** So long it may still turn out that somebody only typed. A first guess. */
export const MEANT = 700;

/** So long what comes next takes no click, and so long a double click can last where somebody set it slow. */
const SETTLES = 400;
const DOUBLE = 900;

/** Keeps one decision for a moment before the server hears of it. On the screen it is done at once, so nobody waits. Sending
 * it first and taking it back would be worse: an agent could follow a yes in between that nobody meant. */
export class Holding {
  #held: Held | undefined;
  /** When the last decision was. */
  #at: number | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;

  hold(held: Held): void {
    // Whoever decides the next one meant this one.
    this.settle();
    this.#held = held;
    this.#at = performance.now();
    this.#timer = setTimeout(() => this.settle(), MEANT);
  }

  /** Whether a click comes so soon after a decision that it was for the button before, or is the second half of a double one.
   * `detail` counts the clicks at one place, and is 0 for a key. */
  isTooSoon({ detail, timeStamp }: Pick<MouseEvent, "detail" | "timeStamp">): boolean {
    return detail > 0 && this.#at !== undefined && (timeStamp - this.#at < SETTLES || (detail > 1 && timeStamp - this.#at < DOUBLE));
  }

  /** It was meant. */
  settle(isLeaving = false): void {
    this.#take()?.send(isLeaving);
  }

  /** It was not meant. Says whether there was something. */
  drop(): boolean {
    const held = this.#take();
    held?.back();
    return held !== undefined;
  }

  #take(): Held | undefined {
    clearTimeout(this.#timer);
    const held = this.#held;
    this.#held = undefined;
    return held;
  }
}

/** The one of this window. Whoever leaves meant what they decided. */
export const holding = new Holding();
if (typeof window !== "undefined") window.addEventListener("pagehide", () => holding.settle(true));
