import { useEffect, useRef } from "react";

import { chosen } from "../client/kept.ts";
import { COMMANDS, type Command } from "./commands.ts";

/** What a browser says for each key while letters are put together. */
const COMPOSING = 229;

type About = { isMac: boolean; hasLetters: () => boolean };

/** The one place that hears the keys of the whole page and does what the list of commands says. A key that only one part
 * of a page has, such as an arrow in a menu, stays with that part. */
export class Keys {
  readonly #commands: readonly Command[];
  readonly #about: About;
  /** The last one that can do something does it. */
  readonly #can = new Map<string, (() => void)[]>();

  constructor(commands: readonly Command[], about: About) {
    this.#commands = commands;
    this.#about = about;
  }

  /** Says that something on the screen can do this now. What it gives takes that back. */
  can(id: string, does: () => void): () => void {
    if (!this.#commands.some((one) => one.id === id)) throw new Error(`\`${id}\` is not in web/app/commands.json. Add it there first.`);
    this.#can.set(id, [...(this.#can.get(id) ?? []), does]);
    return () => this.#can.set(id, (this.#can.get(id) ?? []).filter((one) => one !== does));
  }

  hear = (event: KeyboardEvent): void => {
    if (event.defaultPrevented || event.isComposing || event.keyCode === COMPOSING) return;
    const key = this.#keyOf(event);
    if (key === undefined || !this.#isFree(key, event.target)) return;
    const found = this.#commands.find(({ id, keys }) => keys?.includes(key) && this.#can.get(id)?.length);
    if (!found) return;
    event.preventDefault();
    // A held key counts once.
    if (!event.repeat) this.#can.get(found.id)?.at(-1)?.();
  };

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

/** The keys of this window. After all that is open has heard a key, it is their turn. */
const keys = new Keys(COMMANDS, { isMac, hasLetters: () => chosen("letters") !== "off" });
if (typeof window !== "undefined") window.addEventListener("keydown", keys.hear);

/** What this part of the app can do as long as it is on the screen. Without a function it cannot now. */
export function useCommands(does: Readonly<Record<string, (() => void) | undefined>>): void {
  const last = useRef(does);
  useEffect(() => {
    last.current = does;
  });
  const now = Object.keys(does).filter((id) => does[id]).join(" ");
  useEffect(() => {
    const ends = now.split(" ").filter(Boolean).map((id) => keys.can(id, () => last.current[id]?.()));
    return () => ends.forEach((end) => end());
  }, [now]);
}
