import { useId, useRef, useState, type KeyboardEvent, type ReactNode, type RefObject } from "react";

import { Sign } from "../design/signs.tsx";
import { isAgent, large, lastPart, nameOf } from "./words.ts";
import "./at-names.css";

/** How somebody is called behind an `@`: in one word. */
export const wordFor = (key: string): string => (isAgent(key) ? lastPart(key) : lastPart(key).split("-").map(large).join("-"));

const BEGUN = /(?<![\p{L}\p{N}_@.-])@([\p{L}\p{N}_-]*)$/u;
/** Whom one can name with what was begun behind an `@`. With `isFirst` a name counts only as the first word. */
export function offered(words: string, who: readonly string[], isFirst = false): string[] {
  const found = BEGUN.exec(words);
  if (!found || (isFirst && words.slice(0, found.index).trim())) return [];
  return who.filter((key) => wordFor(key).toLowerCase().startsWith(found[1]!.toLowerCase())).slice(0, 8);
}

type Field = HTMLInputElement | HTMLTextAreaElement;
type Own<One extends Field> = { words: string; setWords: (words: string) => void; who: readonly string[]; input: RefObject<One | null>; isFirst?: boolean };

/** The list of names behind an `@`, for a line or a box to write in. `onKeyDown` says whether the key was for the list. */
export function useAtNames<One extends Field>({ words, setWords, who, input, isFirst = false }: Own<One>) {
  const [list, setList] = useState({ before: "", at: 0 });
  /** Whom a person took from the list, by the word that stands for them. */
  const chosen = useRef(new Map<string, string>());
  const names = useId();
  // Made from the words each time: whoever types faster than the names come still gets them.
  const { before, at } = list;
  const all = offered(before, who, isFirst);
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
  const onKeyDown = (event: KeyboardEvent): boolean => {
    if (!all.length || event.nativeEvent.isComposing) return false;
    const { key } = event;
    const step = { ArrowDown: 1, ArrowUp: -1 }[key];
    if (step) setList({ before, at: (at + step + all.length) % all.length });
    else if ((key === "Enter" && !event.metaKey && !event.ctrlKey) || key === "Tab") choose(all[at] ?? all[0]!);
    else if (key === "Escape") close();
    else return false;
    // Else Escape would close what this stands in too.
    event.stopPropagation();
    event.preventDefault();
    return true;
  };
  const shown: ReactNode = all.length > 0 && (
    <div className="ats" id={names} role="listbox" aria-label="Whom to ask">
      {all.map((key, nth) => (
        <button key={key} id={`${names}${nth}`} type="button" role="option" aria-selected={nth === at} tabIndex={-1} onPointerDown={(event) => event.preventDefault()} onClick={() => choose(key)}>
          <Sign name={isAgent(key) ? "agent" : "person"} />
          <bdi>{nameOf(key)}</bdi>
          {isAgent(key) && <span className="unseen">, agent</span>}
        </button>
      ))}
    </div>
  );
  return {
    chosen,
    shown,
    onKeyDown,
    onType: ({ value, selectionStart }: One) => {
      setWords(value);
      setList({ before: value.slice(0, selectionStart ?? value.length), at: 0 });
    },
    field: { role: "combobox", "aria-expanded": all.length > 0, "aria-controls": names, "aria-activedescendant": all.length ? `${names}${at}` : undefined, onBlur: close } as const,
  };
}
