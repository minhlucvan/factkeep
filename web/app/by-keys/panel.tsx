import type { ReactNode } from "react";

import { COMMANDS, type Command } from "../commands.ts";
import { SEND } from "../key-names.ts";
import { keys } from "../keys.ts";
import { Caps } from "../caps.tsx";

/** These hold at every place, and have a part of their own. */
const ALWAYS = ["down", "up", "left", "right", "back", "look", "undo", "find", "hand", "keys", "side", "settings", "give"];
const FIRST: Readonly<Record<string, string>> = { g: "Go to", a: "Add", s: "Show", q: "Macro" };

const isLong = ({ keys: own }: Command): boolean => own?.[0]?.includes(" ") === true && own[0] !== " ";
const single = (all: readonly Command[]): readonly Command[] => all.filter((one) => one.keys && !isLong(one) && !ALWAYS.includes(one.id));

/** The parts of the panel. Each has only what can be done at this place now. */
export function partsOf(now: readonly Command[]): { name: string; all: readonly Command[] }[] {
  // Whoever has parts of a page selected, or carries them, does something with these.
  const own = now.filter(({ id, where }) => /^(parts|carry)$/.test(where) && id !== "part-enter");
  const has = (id: string) => now.filter((one) => one.id === id);
  const always = ["down", "back", "right", "look", "undo", "hand", "find"].flatMap(has);
  const chains = Object.entries(FIRST).map(([first, name]) => ({ name, all: now.filter((one) => one.keys?.some((key) => key.startsWith(`${first} `))) }));
  if (own.length) return [{ name: "Selected", all: [...has("down"), ...has("part"), ...own, ...has("hand"), ...has("undo"), ...has("back")] }];
  return [{ name: "Here", all: single(now) }, { name: "Everywhere", all: always }, ...chains].filter(({ all }) => all.length > 0);
}

const NAMES: Readonly<Record<string, string>> = { down: "Move", move: "Move it", right: "Side to side", back: "Back", find: "Find, or do", undo: "Take back", hand: "Hand work over", look: "Look inside" };

/** With parts of a page selected, the arrows go to another one, and `M` is what moves. */
const SELECTED: Readonly<Record<string, string>> = { down: "Another part", part: "More", back: "Let go" };

type Own = { now: readonly Command[]; lit: string; used: ReadonlySet<string>; isWriting: boolean; onClose: () => void };
const LIT: Readonly<Record<string, string>> = { up: "down", left: "right" };

/** The keys that work here, as long as somebody wants to see them. It stays, and covers nothing. */
export function KeysPanel({ now, lit, used, isWriting, onClose }: Own) {
  const row = (one: Command, name: string): ReactNode => (
    <button key={one.id} type="button" className={[used.has(one.id) && "used", (LIT[lit] ?? lit) === one.id && "lit"].filter(Boolean).join(" ") || undefined} onClick={() => keys.run(one.id, "click")}>
      <Caps of={one.id} />
      {(name === "Selected" ? SELECTED[one.id] : undefined) ?? NAMES[one.id] ?? one.short ?? one.name}
    </button>
  );
  return (
    // A press on it takes the keyboard from nothing.
    <section id="keys" aria-label="Keys" onMouseDown={(event) => event.preventDefault()}>
      {isWriting ? (
        <section>
          <h3>While you write</h3>
          <div>
            <button type="button" onClick={() => keys.run("back", "click")}>
              <span className="caps">
                <kbd>Esc</kbd>
              </span>
              Done
            </button>
            <p>
              <span className="caps">
                <kbd>{SEND}</kbd>
              </span>
              Send, or hand over
            </p>
          </div>
        </section>
      ) : (
        partsOf(now).map(({ name, all }) => (
          <section key={name}>
            <h3>{name}</h3>
            <div>
              {all.flatMap((one) => (one.id === "down" && name !== "Selected" ? [row(one, name), <Open key="open" />] : [row(one, name)]))}
            </div>
          </section>
        ))
      )}
      <button type="button" className="ib" aria-label="Hide the keys" title="Hide the keys" onClick={onClose}>
        ×
      </button>
    </section>
  );
}

/** The browser has this one itself: it opens a link and presses a button. */
const Open = () => (
  <button type="button" onClick={() => (document.activeElement as HTMLElement | null)?.click()}>
    <span className="caps">
      <kbd>Enter</kbd>
    </span>
    Open
  </button>
);

/** What can come after the first key of a chain. */
export function ChainHint({ chain, now, letters }: { chain: string; now: readonly Command[]; letters: readonly string[] }) {
  const next = now.flatMap((one) => one.keys?.filter((key) => key.startsWith(`${chain} `) && !key.endsWith("*")).map((key) => ({ one, key: key.slice(2) })) ?? []);
  return (
    <>
      <kbd>{chain.toUpperCase()}</kbd>
      <b>{FIRST[chain]}</b>
      {next.map(({ one, key }) => (
        <button key={one.id} type="button" onClick={() => (keys.endChain(), keys.run(one.id, "click"))}>
          <kbd>{key.toUpperCase()}</kbd>
          {one.short ?? one.name}
        </button>
      ))}
      {chain === "q" &&
        letters.map((letter) => (
          <button key={letter} type="button" onClick={() => (keys.endChain(), keys.run("play", "click", `q ${letter}`))}>
            <kbd>{letter.toUpperCase()}</kbd>
          </button>
        ))}
    </>
  );
}
/** The commands that a key and no click ran at once, so nothing has to be said about them. */
export const isPlain = (id: string): boolean => ["down", "up", "left", "right", "look", "find", "keys", "back", "edit", "rename", "comment", "different", "later", "move", "pick", "hand", "beside", "yes", "undo", "give", "side", "settings", "property", "again", "record", "play", "part", "part-more", "part-less", "part-edit", "part-enter", "part-move", "part-delete", "part-put", "part-ask", "part-take", "part-keep"].includes(id) || !COMMANDS.some((one) => one.id === id);
