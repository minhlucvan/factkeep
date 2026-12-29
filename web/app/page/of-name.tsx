import { useEffect, useEffectEvent, useRef, useState, type KeyboardEvent, type MouseEvent } from "react";

import type { Column } from "../../client/shapes.ts";
import { Sign, type SignName } from "../../design/signs.tsx";
import { whyNoName } from "./naming.ts";

/** What a person typed as the new name. Nothing if it is as before, and `why` if nobody can use it. */
export function newName(before: string, typed: string, others: readonly Column[]): { name?: string; why?: string } {
  const name = typed.trim();
  if (!name || name === before) return {};
  const why = whyNoName(name, others);
  return why ? { why } : { name };
}

export type Way = { name: string; href: string; isOutside: boolean; onOpen: (event: MouseEvent) => void };
type Own = {
  name: string;
  /** The other properties, whose names are taken. */
  known: readonly Column[];
  forPrograms: string;
  /** Where some of its value leads. */
  ways: readonly Way[] | undefined;
  /** What people call the place whose pages all have this property. */
  place: string;
  /** The kind that this property belongs to. What one changes here holds for all its pages. */
  ofKind?: { name: string; all: string; sign: SignName; href: string; onOpen: (event: MouseEvent) => void } | undefined;
  onRename: ((name: string) => void) | undefined;
  onFrom: (() => void) | undefined;
  onOff: (() => void) | undefined;
  onCopy: () => void;
  onTell: (why: string) => void;
  onEnd?: () => void;
};

/** What one can do with a property. A new name is kept with Enter, and also if the window closes. Escape leaves it. */
export function OfName({ name, known, forPrograms, ways = [], place, ofKind, onRename, onFrom, onOff, onCopy, onTell, onEnd }: Own) {
  const [words, setWords] = useState(name);
  const isDone = useRef(false);
  const [isMore, setMore] = useState(false);
  /** Says whether the window can close. */
  const keep = (): boolean => {
    if (isDone.current) return true;
    const { name: now, why } = newName(name, words, known);
    if (why) onTell(why);
    if (why) return false;
    isDone.current = true;
    if (now !== undefined) onRename?.(now);
    return true;
  };
  const leave = useEffectEvent(keep);
  useEffect(() => () => void leave(), []);
  const press = (event: KeyboardEvent) => {
    if (event.key === "Escape") isDone.current = true;
    if (event.key === "Enter" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      if (keep()) onEnd?.();
    }
  };
  return (
    <>
      {onRename && <input aria-label="Name of the property" maxLength={100} value={words} onFocus={(event) => event.target.select()} onChange={(event) => setWords(event.target.value)} onKeyDown={press} />}
      {onFrom && (
        <button type="button" onClick={onFrom}>
          <Sign name="clock" />
          Where it comes from
        </button>
      )}
      {ways.map(({ name: to, href, isOutside, onOpen }) => (
        <a key={href} href={href} {...(isOutside && { target: "_blank", rel: "noopener noreferrer" })} onClick={isOutside ? undefined : onOpen}>
          <Sign name={isOutside ? "link" : "doc"} />
          Open {to}
        </a>
      ))}
      {ofKind && (
        <a href={ofKind.href} onClick={ofKind.onOpen}>
          <Sign name={ofKind.sign} />
          All about {ofKind.name}
        </a>
      )}
      {onOff && (
        <button type="button" className="bad" onClick={onOff}>
          <Sign name="trash" />
          Take off
        </button>
      )}
      <button type="button" aria-expanded={isMore} onClick={() => setMore(!isMore)}>
        <Sign name="more" />
        More
      </button>
      {isMore && (
        <button type="button" onClick={onCopy}>
          <span>
            Name for programs <small>{forPrograms}</small>
          </span>
        </button>
      )}
      {onRename && <p className="foot">{ofKind ? `A change here holds for all ${ofKind.all}.` : `A new name holds for all pages in ${place}.`}</p>}
    </>
  );
}
