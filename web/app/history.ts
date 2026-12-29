/** The only place that writes into the history of the browser. Safari refuses the 101st change within 10 seconds, and a
 * fault that nobody catches would leave a blank page. Gives whether the change was made. */
export function changeHistory(how: "pushState" | "replaceState", state: unknown, address?: string): boolean {
  try {
    history[how](state, "", address);
    return true;
  } catch (why) {
    if (why instanceof DOMException && why.name === "SecurityError") return false;
    throw why;
  }
}

/** Opening a page changes what is kept several times: its address, then its title and its sign. */
const SOON = 250;
const AGAIN = 1_000;

/** What an entry of the history keeps for a reload. Many changes are written once, and what was refused is written later. */
export class KeptState {
  #waits: object | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;

  put(part: object): void {
    this.#waits = part;
    this.#in(SOON);
  }

  /** Writes now what still waits. */
  write(): void {
    clearTimeout(this.#timer);
    if (!this.#waits) return;
    if (changeHistory("replaceState", { ...history.state, ...this.#waits })) this.#waits = undefined;
    else this.#in(AGAIN);
  }

  #in(time: number): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.write(), time);
  }
}
