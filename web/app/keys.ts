import { useEffect, useRef } from "react";

import { chosen } from "../client/kept.ts";
import { COMMANDS, type Command } from "./commands.ts";
import { holding, MEANT, type Holding } from "./holding.ts";

/** So long no letter may come before letters are keys again, once somebody typed where no text is. A first guess. */
const PAUSE = 600;
/** What a browser says for each key while letters are put together. */
const COMPOSING = 229;

/** What a press came to, if no command says it itself: letters without a text, a letter without a use here, or one whose
 * command cannot work before its page is there. */
export type Heard = "typing" | "nothing" | "not yet";

type About = { isMac: boolean; hasLetters: () => boolean; holding: Holding; tell: (what: Heard) => void };

/** The one place that hears the keys of the whole page and does what the list of commands says. A key that only one part
 * of a page has, such as an arrow in a menu, stays with that part. */
export class Keys {
  readonly #commands: readonly Command[];
  readonly #about: About;
  /** The last one that can do something does it. */
  readonly #can = new Map<string, (() => void)[]>();
  /** What the screen will be able to do, as soon as all of it is there. */
  readonly #soon = new Map<string, number>();
  /** When the last letter came that was only typed. */
  #typed = -Infinity;
  #isMissed = false;
  /** The first letter after a click that hit nothing. One alone is a key, and with another one it is a word. */
  #first: ReturnType<typeof setTimeout> | undefined;

  constructor(commands: readonly Command[], about: About) {
    this.#commands = commands;
    this.#about = about;
  }

  /** Says that something on the screen can do this now, or will soon if there is no function yet. What it gives takes that
   * back. */
  can(id: string, does: (() => void) | undefined): () => void {
    if (!this.#commands.some((one) => one.id === id)) throw new Error(`\`${id}\` is not in web/app/commands.json. Add it there first.`);
    if (!does) {
      const count = (by: number) => void this.#soon.set(id, (this.#soon.get(id) ?? 0) + by);
      count(1);
      return () => count(-1);
    }
    this.#can.set(id, [...(this.#can.get(id) ?? []), does]);
    return () => this.#can.set(id, (this.#can.get(id) ?? []).filter((one) => one !== does));
  }

  /** A click hit nothing that takes words or does something. */
  missed(): void {
    this.#isMissed = true;
  }

  hit(): void {
    this.#isMissed = false;
  }

  hear = (event: KeyboardEvent): void => {
    if (event.defaultPrevented || event.isComposing || event.keyCode === COMPOSING) return;
    const key = this.#keyOf(event);
    if (key === undefined || !this.#isFree(key, event.target)) return;
    const isLetter = /^[\p{L}\p{N}]$/u.test(key);
    if (isLetter && !event.repeat && this.#isTyping(event.timeStamp)) return;
    const mine = this.#commands.filter(({ keys }) => keys?.includes(key));
    const found = mine.find(({ id }) => this.#can.get(id)?.length);
    if (!found) {
      if (!isLetter || event.repeat) return;
      if (mine.some(({ id }) => this.#soon.get(id))) {
        this.#about.holding.settle();
        return this.#about.tell("not yet");
      }
      this.#typed = event.timeStamp;
      return this.#about.tell(this.#about.holding.drop() ? "typing" : "nothing");
    }
    event.preventDefault();
    // A held key counts once.
    if (event.repeat) return;
    if (!isLetter || !this.#isMissed) return this.#run(found);
    this.#isMissed = false;
    this.#first = setTimeout(() => this.#run(found), MEANT);
  };

  /** Whether this letter is one of a word that somebody types without a text. */
  #isTyping(now: number): boolean {
    const isSecond = this.#first !== undefined;
    if (!isSecond && now - this.#typed >= PAUSE) return false;
    clearTimeout(this.#first);
    this.#first = undefined;
    this.#typed = now;
    if (isSecond) this.#about.tell("typing");
    return true;
  }

  #run({ id }: Command): void {
    this.#first = undefined;
    // Whoever goes on with something else meant what they decided. The way back is no such thing.
    if (id !== "undo") this.#about.holding.settle();
    this.#can.get(id)?.at(-1)?.();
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
    return mod ? `mod+${letter}` : letter;
  }

  #isFree(key: string, target: EventTarget | null): boolean {
    if (key.startsWith("mod+")) return true;
    // The target may be the document, which lies in nothing.
    const at = target as Partial<Element> | null;
    if (at?.closest?.("[role=dialog], [role=menu]")) return false;
    // Whoever writes only writes.
    return key.length > 1 || (this.#about.hasLetters() && !at?.closest?.("input, textarea, select, [contenteditable]"));
  }
}

/** The letter that stands on the key. Without Latin letters on the keyboard, its place says which one is meant. */
function letterOf({ key, code }: KeyboardEvent): string {
  if (key.length > 1) return key;
  const isOther = /^\p{L}$/u.test(key) && !/^\p{Script=Latin}$/u.test(key);
  return (isOther && /^Key([A-Z])$/.exec(code)?.[1] ? code.slice(3) : key).toLowerCase();
}

const isMac = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);

/** What takes a click. */
const HITS = "a, button, input, textarea, select, summary, label, [contenteditable], [role=dialog], [role=menu], [tabindex='0']";

/** The keys of this window. After all that is open has heard a key, it is their turn. */
const keys = new Keys(COMMANDS, { isMac, hasLetters: () => chosen("letters") !== "off", holding, tell: (what) => told.forEach((tell) => tell(what)) });
const told = new Set<(what: Heard) => void>();
/** Tells what a press came to when no command says it itself. What it gives ends that. */
export function hears(tell: (what: Heard) => void): () => void {
  told.add(tell);
  return () => void told.delete(tell);
}
if (typeof window !== "undefined") {
  window.addEventListener("keydown", keys.hear);
  window.addEventListener("pointerdown", ({ target }) => (target instanceof Element && target.closest(HITS) ? keys.hit() : keys.missed()), { capture: true });
}

/** What this part of the app can do as long as it is on the screen. Without a function it cannot yet. What it never can does
 * not belong here. */
export function useCommands(does: Readonly<Record<string, (() => void) | undefined>>): void {
  const last = useRef(does);
  useEffect(() => {
    last.current = does;
  });
  // Those that wait for something have a sign before them.
  const now = Object.keys(does).map((id) => (does[id] ? id : `!${id}`)).join(" ");
  useEffect(() => {
    const ends = now.split(" ").filter(Boolean).map((id) => (id.startsWith("!") ? keys.can(id.slice(1), undefined) : keys.can(id, () => last.current[id]?.())));
    return () => ends.forEach((end) => end());
  }, [now]);
}
