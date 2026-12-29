import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import { countOf, find, VIEWS, type Filters, type Mode, type ViewName } from "./choosing.ts";
import { ThingRow } from "./row.tsx";
import type { Thing } from "../drawing/index.ts";
import { KINDS, viewWords } from "./words.ts";

type Own = { things: readonly Thing[]; decides: boolean; total: number; filters: Filters; mode: Mode; view: ViewName; onMode: (mode: Mode) => void; onView: (view: ViewName) => void; onChoose: (one: Thing) => void };

/** How to look, the views, and the line to look for one thing. */
export function Bar({ things, decides, total, filters, mode, view, onMode, onView, onChoose }: Own) {
  return (
    <>
      <div className="graph-modes" role="group" aria-label="How to look">
        {(["map", "trace"] as const).map((one) => (
          <button key={one} type="button" aria-pressed={mode === one} onClick={() => onMode(one)}>
            {one === "map" ? "Map" : "Trace"}
          </button>
        ))}
      </div>
      <div className="graph-views" role="group" aria-label="Views">
        {(Object.keys(VIEWS) as ViewName[]).map((one) => (
          <button key={one} type="button" aria-pressed={mode === "map" && view === one} onClick={() => onView(one)}>
            {viewWords(one, decides)} <span className="soft">{countOf(things, filters, one, total)}</span>
          </button>
        ))}
      </div>
      <Find things={things} onChoose={onChoose} />
    </>
  );
}

function Find({ things, onChoose }: Pick<Own, "things" | "onChoose">) {
  const [words, setWords] = useState("");
  const [isOpen, setOpen] = useState(false);
  const box = useRef<HTMLInputElement>(null);
  const part = useRef<HTMLDivElement>(null);
  useEffect(() => {
    // The key that people know from other programs. Whoever writes gets the letter.
    const listen = (event: globalThis.KeyboardEvent) => {
      const { target } = event;
      if (event.key !== "/" || event.metaKey || event.ctrlKey || event.altKey || (target instanceof HTMLElement && target.closest("input, textarea, select, [contenteditable], [role=dialog]"))) return;
      event.preventDefault();
      box.current?.focus();
    };
    document.addEventListener("keydown", listen);
    return () => document.removeEventListener("keydown", listen);
  }, []);
  const found = isOpen ? find(things, words) : [];
  const choose = (one: Thing) => {
    setOpen(false);
    onChoose(one);
  };
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.nativeEvent.isComposing) return;
    const all = [...event.currentTarget.querySelectorAll<HTMLElement>("input, button")];
    const at = all.findIndex((one) => one === event.target);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key];
    if (event.key === "Escape" && isOpen && words.trim()) {
      event.preventDefault();
      setOpen(false);
      box.current?.focus();
    } else if (to !== undefined && all.length > 1) {
      event.preventDefault();
      all[(to + all.length) % all.length]?.focus();
    } else if (event.key === "Enter" && at === 0 && found[0]) {
      event.preventDefault();
      choose(found[0]);
    }
  };
  return (
    <div
      ref={part}
      className="graph-find"
      onKeyDown={onKeyDown}
      onBlur={({ relatedTarget }) => {
        if (!part.current?.contains(relatedTarget)) setOpen(false);
      }}
    >
      <input
        ref={box}
        type="search"
        autoComplete="off"
        placeholder="Find in the graph"
        aria-label="Find in the graph"
        value={words}
        onFocus={() => setOpen(true)}
        onChange={({ target }) => {
          setWords(target.value);
          setOpen(true);
        }}
      />
      {isOpen && words.trim() && (
        <div className="graph-hits" role="group" aria-label="What was found">
          {found.map((one) => (
            <ThingRow key={one.id} one={one} says={one.place?.name ?? KINDS[one.kind]} onChoose={choose} />
          ))}
          {!found.length && (
            <p className="soft" role="status">
              Nothing has these words.
            </p>
          )}
        </div>
      )}
    </div>
  );
}
