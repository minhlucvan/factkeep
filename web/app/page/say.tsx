import { useId, useRef, useState, type KeyboardEvent, type RefObject } from "react";

import { Sign } from "../../design/signs.tsx";
import { useWords } from "../using.tsx";
import { isAgent, nameOf } from "../words.ts";
import { mentionsIn, wordFor } from "./threads.ts";

/** The sign of a person or an agent beside what they said. */
export const Face = ({ who }: { who: string }) => (
  <span className={isAgent(who) ? "av a" : "av"} aria-hidden="true">
    {isAgent(who) ? <Sign name="agent" /> : nameOf(who).slice(0, 1)}
  </span>
);

const BEGUN = /(?<![\p{L}\p{N}_@.-])@([\p{L}\p{N}_-]*)$/u;
/** Whom one can name with what was begun behind an `@`. */
export function offered(words: string, who: readonly string[]): string[] {
  const begun = BEGUN.exec(words)?.[1]?.toLowerCase();
  return begun === undefined ? [] : who.filter((key) => wordFor(key).toLowerCase().startsWith(begun)).slice(0, 8);
}

type Own = { id: string; box: string; name: string; hint: string; me: string; who: readonly string[]; own?: RefObject<HTMLInputElement | null>; onSend: (words: string, mentions: string[]) => Promise<boolean> };

/** One line to write a comment in. Enter sends it, and an `@` lists whom one can ask. What stands in it stays until it was
 * sent, also on another page. */
export function Say({ id, box, name, hint, me, who, own, onSend }: Own) {
  const [words, setWords] = useWords(id, box);
  const [list, setList] = useState({ before: "", at: 0 });
  const mine = useRef<HTMLInputElement>(null);
  const input = own ?? mine;
  /** Whom a person took from the list, by the word that stands for them. */
  const chosen = useRef(new Map<string, string>());
  const names = useId();
  // Made from the words each time: whoever types faster than the names come still gets them.
  const { before, at } = list;
  const all = offered(before, who);
  const close = () => setList({ before: "", at: 0 });
  const choose = (key: string) => {
    const caret = input.current?.selectionStart ?? words.length;
    const said = words.slice(0, caret).replace(BEGUN, `@${wordFor(key)} `);
    chosen.current.set(wordFor(key).toLowerCase(), key);
    setWords(said + words.slice(caret).trimStart());
    close();
    input.current?.focus();
    requestAnimationFrame(() => input.current?.setSelectionRange(said.length, said.length));
  };
  const send = async () => {
    const said = words.trim();
    if (said && (await onSend(said, mentionsIn(said, who, chosen.current)))) {
      setWords("");
      chosen.current.clear();
    }
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.nativeEvent.isComposing) return;
    const { key } = event;
    if (all.length) {
      const step = { ArrowDown: 1, ArrowUp: -1 }[key];
      if (step) setList({ before, at: (at + step + all.length) % all.length });
      else if (key === "Enter" || key === "Tab") choose(all[at] ?? all[0]!);
      else if (key === "Escape") close();
      else return;
      // Else Escape would close what this stands in too.
      event.stopPropagation();
    } else if (key === "Enter") void send();
    else return;
    event.preventDefault();
  };
  return (
    <div className="cw">
      <Face who={me} />
      <input
        ref={input}
        aria-label={name}
        placeholder={hint}
        maxLength={10000}
        autoComplete="off"
        role="combobox"
        aria-expanded={all.length > 0}
        aria-controls={names}
        aria-activedescendant={all.length ? `${names}${at}` : undefined}
        value={words}
        onChange={({ target: { value, selectionStart } }) => {
          setWords(value);
          setList({ before: value.slice(0, selectionStart ?? value.length), at: 0 });
        }}
        onKeyDown={onKeyDown}
        onBlur={close}
      />
      {all.length > 0 && (
        <div className="ats" id={names} role="listbox" aria-label="Whom to ask">
          {all.map((key, nth) => (
            <button key={key} id={`${names}${nth}`} type="button" role="option" aria-selected={nth === at} tabIndex={-1} onPointerDown={(event) => event.preventDefault()} onClick={() => choose(key)}>
              <Sign name={isAgent(key) ? "agent" : "person"} />
              <bdi>{nameOf(key)}</bdi>
              {isAgent(key) && <span className="unseen">, agent</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
