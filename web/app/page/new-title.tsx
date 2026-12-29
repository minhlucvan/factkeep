import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";

import { UNTITLED } from "../../design/title.tsx";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import type { Writing } from "./editor/index.tsx";
import { FirstKeys, writeLines, type Typed } from "./first-keys.ts";
import { keepTyped } from "./making.ts";

/** The title of a page that was made a moment ago, beside the list that it stands in. It is there before the page has come,
 * and `typed` is what was written before that. Enter goes on to the text. As long as one cannot write there, each key is
 * kept for it, so none is lost and none presses a button. `isStuck` says that the text will not come, and `toText` puts the
 * cursor into it. */
export function NewTitle({ place, typed, writing, isStuck, toText }: { place: string; typed: Typed; writing: Writing | undefined; isStuck: boolean; toText: () => HTMLElement | null }) {
  const space = useSpace();
  const { tell } = useTelling();
  const box = useRef<HTMLTextAreaElement>(null);
  const [first = "", ...lines] = typed.words.split("\n");
  /** What stands in the box while someone writes. It can end with a space, and a title cannot. */
  const [words, setWords] = useState<string | undefined>(first);
  const told = useSyncExternalStore(
    useCallback((tell: () => void) => writing?.watch(tell) ?? (() => undefined), [writing]),
    () => writing?.told.title,
  );
  const shown = words ?? (told === undefined || told === UNTITLED ? "" : told);
  /** What goes into the text as soon as one can write there. */
  const waits = useRef<{ keys: FirstKeys; words: string }>(undefined);
  const wait = (words: string, isHere: boolean) => {
    const keys = new FirstKeys(window);
    waits.current = { keys, words };
    if (isHere) keys.keep();
  };
  const taken = () => {
    const now = waits.current;
    const { words, isHere } = now?.keys.take() ?? { words: "", isHere: false };
    waits.current = undefined;
    return { lines: now ? (now.words + words).split("\n") : [], isHere };
  };
  const now = useRef({ shown, writing });
  now.current = { shown, writing };
  const keep = () => void keepTyped(space, place, now.current.shown, taken().lines).catch((error: unknown) => tell(whyOf(error)));

  useLayoutEffect(() => {
    if (lines.length) wait(lines.join("\n"), typed.isHere);
    // Whoever went on to something else meanwhile keeps the keyboard there.
    if (!typed.isHere) return;
    box.current?.focus({ preventScroll: true });
    box.current?.setSelectionRange(first.length, first.length);
  }, []);
  useEffect(() => {
    if (!writing) return undefined;
    writing.entitle(now.current.shown);
    // The text is on the screen a moment after this.
    const soon = setTimeout(() => {
      const { lines, isHere } = taken();
      if (!isHere && !lines.some(Boolean)) return;
      const before = document.activeElement;
      writeLines(lines, toText());
      if (!isHere && before instanceof HTMLElement) before.focus({ preventScroll: true });
    });
    return () => clearTimeout(soon);
  }, [writing]);
  useEffect(() => {
    if (isStuck) keep();
  }, [isStuck]);
  // Whoever closes the page before one can write in it leaves nothing behind.
  useEffect(() => () => (now.current.writing && !waits.current ? undefined : keep()), []);
  return (
    <>
      <h2 className="unseen">{shown || UNTITLED}</h2>
      <textarea
        ref={box}
        className="name"
        rows={1}
        placeholder={UNTITLED}
        aria-label="Title"
        value={shown}
        onChange={(event) => {
          const now = event.target.value.replace(/\n/g, " ");
          setWords(now);
          writing?.entitle(now);
        }}
        onBlur={() => {
          if (writing) setWords(undefined);
          else if (isStuck) keep();
        }}
        onKeyDown={(event) => {
          if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
          event.preventDefault();
          if (writing) toText();
          else if (!isStuck && !waits.current) wait("", true);
        }}
      />
    </>
  );
}
