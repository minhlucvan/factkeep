/** Keys that write nothing by themselves, and lead nowhere. */
const SILENT = ["Shift", "Alt", "AltGraph", "Control", "Meta", "CapsLock", "Fn", "Dead", "Process", "Unidentified"];
/** Longer than this no page takes to come. */
const LONGEST = 10_000;

/** What a person typed before their new page was there. `isHere`: they did not go on to anything else. */
export type Typed = { words: string; isHere: boolean };

/** A person who begins a page goes on typing at once. Until the title is there, the keyboard is still on a button: it would
 * open the window again with a space, and hand the letters to nobody. So what they type is kept for the page. Whatever
 * leads away, such as a press or Tab, is no word for it, and ends that. A sign that is put together from two keys is not
 * kept: the browser makes it only in a box. */
export class FirstKeys {
  readonly #where: Pick<Window, "addEventListener" | "removeEventListener"> | undefined;
  #words = "";
  #isHere = false;
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor(where: Pick<Window, "addEventListener" | "removeEventListener"> | undefined) {
    this.#where = where;
  }

  keep(): void {
    this.drop();
    this.#isHere = true;
    this.#where?.addEventListener("keydown", this.#key, { capture: true });
    this.#where?.addEventListener("pointerdown", this.#leave, { capture: true });
    this.#timer = setTimeout(this.#leave, LONGEST);
  }

  /** The title is there and takes them. */
  take(): Typed {
    const typed = { words: this.#words, isHere: this.#isHere };
    this.drop();
    return typed;
  }

  /** No page came. */
  drop(): void {
    this.#leave();
    this.#words = "";
  }

  #leave = (): void => {
    this.#isHere = false;
    clearTimeout(this.#timer);
    this.#where?.removeEventListener("keydown", this.#key, { capture: true });
    this.#where?.removeEventListener("pointerdown", this.#leave, { capture: true });
  };

  #key = (event: KeyboardEvent): void => {
    const { key, metaKey, ctrlKey, altKey, repeat, isComposing } = event;
    if (isComposing || SILENT.includes(key)) return;
    // On some keyboards both together write a sign, such as @.
    const isWritten = !metaKey && ctrlKey === (ctrlKey && altKey) && (key.length === 1 || key === "Enter" || key === "Backspace");
    if (!isWritten) return this.#leave();
    event.preventDefault();
    event.stopImmediatePropagation();
    if (key === "Backspace") this.#words = [...this.#words].slice(0, -1).join("");
    // The key that chose what to begin with may still be down.
    else if (!repeat || this.#words) this.#words += key === "Enter" ? "\n" : key;
  };
}

/** The one keyboard of this window. */
export const firstKeys = new FirstKeys(typeof window === "undefined" ? undefined : window);

const type = (words: string) => words && document.execCommand("insertText", false, words);

/** Writes what was kept: the first line into the title, and the others into the text. They go the way of real keys, so one
 * can also take them back like these. */
export function writeKept(words: string, title: HTMLTextAreaElement, toText: () => HTMLElement | null): void {
  const [first = "", ...lines] = words.split("\n");
  title.focus({ preventScroll: true });
  type(first);
  if (lines.length) writeLines(lines, toText());
}

/** Writes lines into the text that has the cursor. */
export function writeLines(lines: readonly string[], text: HTMLElement | null): void {
  lines.forEach((line, at) => {
    if (at) text?.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", code: "Enter", keyCode: 13, bubbles: true, cancelable: true }));
    type(line);
  });
}
