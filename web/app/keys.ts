import { useEffect, useRef, useSyncExternalStore } from "react";

import { chosen } from "../client/kept.ts";
import type { Held } from "../client/shapes.ts";
import { COMMANDS, type Command } from "./commands.ts";
import { holding, MEANT, type Holding } from "./holding.ts";

/** So long no letter may come before letters are keys again, once somebody typed where no text is. A first guess. */
const PAUSE = 600;
/** What is said so soon after a key came from it. */
const AT_ONCE = 80;
/** What a browser says for each key while letters are put together. */
const COMPOSING = 229;

export type By = "key" | "click";
/** What a press came to. `done`: the command ran. `nothing`: no command has this letter here. `wrong`: it leads nowhere after
 * the keys of an open chain. `not yet`: what the command needs is still on its way. `typing`: these were letters of a word, and
 * nobody has a text open. */
export type Heard = { is: "done"; id: string; by: By; key?: string } | { is: "nothing" | "wrong" | "not yet"; key: string } | { is: "typing" } | { is: "chain" } | { is: "up"; key: string } | { is: "can" } | { is: "changed"; change: Change; done: Promise<unknown> };
/** A change that a person can do again on another page. */
export type Change = { is: "set"; name: string; called: string; held: Held; words: string } | { is: "move"; to: string; name: string };
/** What a command does. `false` leaves the key to the browser. */
export type Does = (by: By, key?: string) => unknown;

type About = { isMac: boolean; hasLetters: () => boolean; holding: Holding; tell: (what: Heard) => void };

/** The one place that hears the keys of the whole page and does what the list of commands says. A key that only one part
 * of a page has, such as an arrow in a menu, stays with that part. */
export class Keys {
  readonly #commands: readonly Command[];
  readonly #about: About;
  /** The last one that can do something does it. If it cannot right now, the one before it does. */
  readonly #can = new Map<string, Does[]>();
  /** What the screen will be able to do, as soon as all of it is there. */
  readonly #soon = new Map<string, number>();
  /** When the last letter came that was only typed. */
  #typed = -Infinity;
  #isMissed = false;
  /** The first letter after a click that hit nothing. One alone is a key, and with another one it is a word. */
  #first: ReturnType<typeof setTimeout> | undefined;
  /** The first key of an open chain, such as `g`. */
  #chain = "";
  /** What had the keyboard when the last key came. What closed by that key has moved it since. */
  target: EventTarget | null = null;
  /** The last key that ran something, and when. */
  #last = { key: "", at: -Infinity };

  constructor(commands: readonly Command[], about: About) {
    this.#commands = commands;
    this.#about = about;
  }

  /** Says that something on the screen can do this now, or will soon if there is no function yet. What it gives takes that
   * back. What holds on each page is the base, and all that a page brings comes before it. */
  can(id: string, does: Does | undefined, isBase = false): () => void {
    if (!this.#commands.some((one) => one.id === id)) throw new Error(`\`${id}\` is not in web/app/commands.json. Add it there first.`);
    if (!does) {
      const count = (by: number) => void this.#soon.set(id, (this.#soon.get(id) ?? 0) + by);
      count(1);
      return () => count(-1);
    }
    const put = (all: Does[]) => {
      this.#can.set(id, all);
      this.#about.tell({ is: "can" });
    };
    const all = this.#can.get(id) ?? [];
    put(isBase ? [does, ...all] : [...all, does]);
    return () => put((this.#can.get(id) ?? []).filter((one) => one !== does));
  }

  /** What can be done now, in the order of the list. */
  now(): readonly Command[] {
    return this.#commands.filter(({ id }) => this.#isThere(id));
  }

  get chain(): string {
    return this.#chain;
  }

  /** Does it, if something on the screen can. Whoever clicks on a command somewhere comes here too. */
  run(id: string, by: By, key?: string): boolean {
    this.#last = { key: by === "key" ? (key ?? "") : "", at: performance.now() };
    // Whoever goes on with something else meant what they decided. The way back is no such thing.
    if (id !== "undo") this.#about.holding.settle();
    const all = [...(this.#can.get(id) ?? [])].reverse();
    if (!all.some((does) => does(by, key) !== false)) return false;
    this.#about.tell({ is: "done", id, by, ...(key !== undefined && { key }) });
    return true;
  }

  /** Something was changed that can be done again. If `done` fails, it was not. */
  changed<Value>(change: Change, done: Promise<Value>): Promise<Value> {
    this.#about.tell({ is: "changed", change, done });
    return done;
  }

  /** The key that brought what is said now, if a key did. */
  get pressed(): string {
    return performance.now() - this.#last.at < AT_ONCE ? this.#last.key : "";
  }

  /** A click hit nothing that takes words or does something. */
  missed(): void {
    this.#isMissed = true;
    this.endChain();
  }

  hit(): void {
    this.#isMissed = false;
    this.endChain();
  }

  /** The person turned to something else. */
  endChain(): void {
    if (this.#chain) this.#open("");
  }

  release = ({ key }: KeyboardEvent): void => this.#about.tell({ is: "up", key });

  hear = (event: KeyboardEvent): void => {
    this.target = event.target;
    if (event.defaultPrevented || event.isComposing || event.keyCode === COMPOSING) return;
    const key = this.#keyOf(event);
    if (key === undefined || !this.#isFree(key, event.target)) return;
    if (this.#chain && this.#goesOn(key, event)) return;
    const isLetter = /^[\p{L}\p{N}]$/u.test(key);
    if (isLetter && !event.repeat && this.#isTyping(event.timeStamp)) return;
    const mine = this.#commands.filter(({ keys }) => keys?.includes(key));
    // What only a part of the app can do stands later in the list, and comes first.
    const all = mine.filter(({ id }) => this.#isThere(id)).reverse();
    const found = all[0];
    const isFirst = isLetter && this.#commands.some(({ id, keys }) => this.#isThere(id) && keys?.some((one) => one.startsWith(`${key} `)));
    if (!found && !isFirst) {
      if (!isLetter || event.repeat) return;
      if (mine.some(({ id }) => this.#soon.get(id))) {
        this.#about.holding.settle();
        return this.#about.tell({ is: "not yet", key });
      }
      this.#typed = event.timeStamp;
      return this.#about.tell(this.#about.holding.drop() ? { is: "typing" } : { is: "nothing", key });
    }
    // A held key counts once, unless it moves something.
    if (event.repeat && !found?.held) return event.preventDefault();
    const does = () => {
      this.#first = undefined;
      return found ? all.some(({ id }) => this.run(id, "key", key)) : this.#open(key);
    };
    if (isLetter && this.#isMissed) {
      this.#isMissed = false;
      this.#first = setTimeout(does, MEANT);
    } else if (does() === false) return;
    event.preventDefault();
  };

  #isThere(id: string): boolean {
    return Boolean(this.#can.get(id)?.length);
  }

  #open(chain: string): void {
    this.#chain = chain;
    this.#about.tell({ is: "chain" });
  }

  /** Takes the next key of an open chain. A key that is no sign ends it, and does what it always does. */
  #goesOn(key: string, event: KeyboardEvent): boolean {
    if ([...key].length > 1) {
      this.endChain();
      if (key !== "Escape") return false;
      event.preventDefault();
      return true;
    }
    event.preventDefault();
    if (event.repeat) return true;
    const both = `${this.#chain} ${key}`;
    const next = this.#commands.find(({ id, keys }) => keys?.includes(both) && this.#isThere(id)) ?? this.#commands.find(({ id, keys }) => /^\p{L}$/u.test(key) && keys?.includes(`${this.#chain} *`) && this.#isThere(id));
    if (next) {
      this.endChain();
      this.run(next.id, "key", both);
    } else if (this.#about.holding.drop()) {
      // As in "yay", where the first letter was a yes.
      this.endChain();
      this.#typed = event.timeStamp;
      this.#about.tell({ is: "typing" });
    } else {
      this.#about.tell({ is: "wrong", key });
    }
    return true;
  }

  /** Whether this letter is one of a word that somebody types without a text. */
  #isTyping(now: number): boolean {
    const isSecond = this.#first !== undefined;
    if (!isSecond && now - this.#typed >= PAUSE) return false;
    clearTimeout(this.#first);
    this.#first = undefined;
    this.#typed = now;
    if (isSecond) this.#about.tell({ is: "typing" });
    return true;
  }

  /** The key as the list writes it, or nothing if it belongs to the browser or the system. */
  #keyOf(event: KeyboardEvent): string | undefined {
    const { metaKey, ctrlKey, altKey, shiftKey } = event;
    // On some keyboards AltGr writes a sign such as \ and says that Control is down.
    const isSign = event.getModifierState("AltGraph");
    const [mod, other] = this.#about.isMac ? [metaKey, ctrlKey] : [ctrlKey && !isSign, metaKey];
    if (other) return undefined;
    const letter = letterOf(event);
    // Whoever needs Shift or Option to write a sign holds it for that. With a letter it is another key.
    if (/^\p{L}$/u.test(letter) ? altKey || (mod && shiftKey) : altKey && !mod) return undefined;
    // With Shift an arrow takes in more, and without parts of a page that belongs to the browser.
    if (shiftKey && letter.startsWith("Arrow")) return mod ? undefined : `shift+${letter}`;
    return mod ? `mod+${letter}` : letter;
  }

  #isFree(key: string, target: EventTarget | null): boolean {
    // The target may be the document, which lies in nothing.
    const at = target as Partial<Element> | null;
    // In a text this belongs to the text.
    if (key.startsWith("mod+") && key !== "mod+z") return true;
    if (at?.closest?.("[role=dialog], [role=menu]")) return false;
    // Here it presses what has the keyboard.
    if (key === " " && at?.closest?.("button, summary, [role=button], [role=switch], [role=tab]")) return false;
    // Whoever writes only writes, and `Escape` ends that.
    if (key !== "Escape" && at?.closest?.("input, textarea, select, [contenteditable]")) return false;
    // What is wider than the page moves with the arrows, as long as nothing in it has the keyboard.
    if (key.startsWith("Arrow") && (at?.closest?.("[role=tablist], [role=grid], [role=radiogroup], [role=slider], [role=application], canvas") || at?.getAttribute?.("role") === "region")) return false;
    return key.length > 1 || this.#about.hasLetters();
  }
}

/** The letter that stands on the key. Without Latin letters on the keyboard, its place says which one is meant. */
function letterOf({ key, code }: KeyboardEvent): string {
  if (key.length > 1) return key;
  const isOther = /^\p{L}$/u.test(key) && !/^\p{Script=Latin}$/u.test(key);
  return (isOther && /^Key([A-Z])$/.exec(code)?.[1] ? code.slice(3) : key).toLowerCase();
}

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);

/** Whether a cursor is in something that takes words. */
export const isWriting = (one: Element | null): boolean => one?.matches("textarea:not([readonly]), [contenteditable=true], [contenteditable=''], [contenteditable=plaintext-only], input:not([type=checkbox], [type=radio], [type=button], [type=range], [type=color], [type=file], [readonly])") ?? false;

/** Whether it takes a click. */
const takes = (target: EventTarget | null): boolean =>
  target instanceof Element && target.closest("a, button, input, textarea, select, summary, label, [contenteditable], [role=dialog], [role=menu], [tabindex='0']") !== null;

const told = new Set<(what: Heard) => void>();
/** The keys of this window. After all that is open has heard a key, it is their turn. */
export const keys = new Keys(COMMANDS, { isMac, hasLetters: () => chosen("letters") !== "off", holding, tell: (what) => told.forEach((tell) => tell(what)) });
/** Tells what each press came to. What it gives ends that. */
export function hears(tell: (what: Heard) => void): () => void {
  told.add(tell);
  return () => void told.delete(tell);
}
if (typeof window !== "undefined") {
  window.addEventListener("keydown", keys.hear);
  window.addEventListener("keyup", keys.release);
  window.addEventListener("blur", () => keys.endChain());
  window.addEventListener("focusin", ({ target }) => target instanceof Element && target.matches("input, textarea, select, [contenteditable]") && keys.endChain());
  window.addEventListener("pointerdown", ({ target }) => (takes(target) ? keys.hit() : keys.missed()), { capture: true });
}

const hasCursor = (): boolean => isWriting(document.activeElement) && document.activeElement?.closest("#main") != null;
const watchCursor = (tell: () => void) => {
  // The next one has the keyboard only after the one before lost it.
  const later = () => void setTimeout(tell);
  for (const name of ["focusin", "focusout"]) document.addEventListener(name, later);
  return () => {
    for (const name of ["focusin", "focusout"]) document.removeEventListener(name, later);
  };
};
/** Whether somebody writes on the page now. */
export const useIsWriting = (): boolean => useSyncExternalStore(watchCursor, hasCursor, () => false);

/** What this part of the app can do as long as it is on the screen. Without a function it cannot yet. What it never can does
 * not belong here. */
export function useCommands(does: Readonly<Record<string, Does | undefined>>, isBase = false): void {
  const last = useRef(does);
  useEffect(() => {
    last.current = does;
  });
  // Those that wait for something have a sign before them.
  const now = Object.keys(does).map((id) => (does[id] ? id : `!${id}`)).join(" ");
  useEffect(() => {
    const ends = now.split(" ").filter(Boolean).map((id) => (id.startsWith("!") ? keys.can(id.slice(1), undefined) : keys.can(id, (by, key) => last.current[id]?.(by, key), isBase)));
    return () => ends.forEach((end) => end());
  }, [now]);
}
