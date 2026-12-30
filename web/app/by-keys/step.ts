/** Which one of `count` has the keyboard after a step. At an end it stays, and says so with nothing. */
export function stepTo(count: number, at: number, by: 1 | -1): number | undefined {
  // Whoever comes from elsewhere begins at the first one.
  if (at < 0) return count > 0 ? 0 : undefined;
  const to = at + by;
  return to < 0 || to >= count ? undefined : to;
}

/** Where the keyboard goes when the entry at this place left the list. */
export const afterGone = (count: number, was: number): number | undefined => (count ? Math.min(was, count - 1) : undefined);

type Step = { from: string; to: string };

/** The way that somebody went, so that a step back finds the entry that they opened. */
export class Trail {
  #steps: Step[] = [];

  get isEmpty(): boolean {
    return this.#steps.length === 0;
  }

  /** Somebody went on. `entry` is the address of what they opened, if it stood in a list. */
  went(from: string, entry: string): void {
    this.#steps.push({ from, to: entry });
  }

  /** Somebody is back at this address, by a key or by a button of the browser. Gives the address of the entry that has the
   * keyboard then. */
  cameTo(address: string): string | undefined {
    const at = this.#steps.findLastIndex(({ from }) => from === address);
    if (at < 0) return undefined;
    const [step] = this.#steps.splice(at);
    return step?.to || undefined;
  }
}
