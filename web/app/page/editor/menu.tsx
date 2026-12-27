import { useEffect, useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode, type RefObject } from "react";

import { Sign, type SignName } from "../../../design/signs.tsx";
import { Tile, type Color, type Look } from "../../../design/tile.tsx";

/** One line of a menu. The elements and classes in this file are those of the approved design. */
export type Line = { id: string; name: string; sign?: SignName; look?: Look; swatch?: Color; says?: string; isChosen?: boolean } | "between";
export type Spot = { left: number; top: number; bottom: number };

/** So far from the edge of the window, and from what it belongs to. */
const [EDGE, GAP] = [8, 4];

/** Puts a box below a place, or above it if there is no room. */
export function spotFor({ left, top, bottom }: Spot, box: { width: number; height: number }, room: { width: number; height: number }): { left: number; top: number } {
  const above = top - box.height - GAP;
  return {
    left: Math.max(EDGE, Math.min(left, room.width - box.width - EDGE)),
    top: bottom + GAP + box.height > room.height && above > 0 ? above : Math.max(EDGE, Math.min(bottom + GAP, room.height - box.height - EDGE)),
  };
}

export function useSpot(box: RefObject<HTMLElement | null>, spot: Spot): void {
  useLayoutEffect(() => {
    const own = box.current;
    if (!own) return;
    const { left, top } = spotFor(spot, own.getBoundingClientRect(), { width: innerWidth, height: innerHeight });
    own.style.left = `${left}px`;
    own.style.top = `${top}px`;
  });
}

function Inside({ line }: { line: Exclude<Line, "between"> }) {
  return (
    <>
      {line.swatch && <span className={`sw tone-${line.swatch}`} />}
      {line.look ? <Tile look={line.look} /> : line.sign && <Sign name={line.sign} />}
      <span>
        {line.name}
        {line.says && <small>{line.says}</small>}
      </span>
      {line.isChosen && (
        <>
          <span className="unseen">, chosen</span>
          <span className="on">
            <Sign name="check" />
          </span>
        </>
      )}
    </>
  );
}

/** What `/` or `@` offers. The keyboard stays in the text, which says with `optionId` which line is meant. */
export function Offers({ id, name, lines, at, spot, onChoose }: { id: string; name: string; lines: readonly Exclude<Line, "between">[]; at: number; spot: Spot; onChoose: (id: string) => void }) {
  const box = useRef<HTMLDivElement>(null);
  const now = useRef<HTMLButtonElement>(null);
  useSpot(box, spot);
  useEffect(() => {
    // In braces: a browser may answer with a promise, and React would take it for what to do at the end.
    now.current?.scrollIntoView({ block: "nearest" });
  }, [at]);
  return (
    <div ref={box} id="sug" className="menu" role="listbox" aria-label={name} onPointerDown={(event) => event.preventDefault()}>
      {lines.map((line, place) => (
        <button key={line.id} ref={place === at ? now : null} type="button" id={optionId(id, line.id)} role="option" aria-selected={place === at} tabIndex={-1} onClick={() => onChoose(line.id)}>
          <Inside line={line} />
        </button>
      ))}
    </div>
  );
}
export const optionId = (id: string, line: string): string => `${id}-${line}`;

/** Where the keyboard goes in a menu. Nothing if the key is not for the menu. */
export function goal(key: string, at: number, count: number): number | undefined {
  if (key === "ArrowDown") return (at + 1) % count;
  if (key === "ArrowUp") return (at - 1 + count) % count;
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  return undefined;
}

/** A menu that has the keyboard while it is open. `field` or what it `says` stands above the lines. */
export function Choices({ name, says = [], lines, spot, field, onChoose, onClose }: { name: string; says?: readonly string[]; lines: readonly Line[]; spot: Spot; field?: ReactNode; onChoose: (id: string) => void; onClose: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const told = useId();
  const close = useRef(onClose);
  useSpot(box, spot);
  useEffect(() => {
    close.current = onClose;
  });
  const buttons = () => [...(list.current?.querySelectorAll("button") ?? [])];
  useEffect(() => {
    if (!field) buttons()[0]?.focus();
    const away = (event: PointerEvent) => {
      if (!box.current?.contains(event.target as Node)) close.current();
    };
    document.addEventListener("pointerdown", away, true);
    return () => document.removeEventListener("pointerdown", away, true);
  }, [name]);
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      event.stopPropagation();
      return onClose();
    }
    const all = buttons();
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    if (at < 0 && !["ArrowDown", "ArrowUp"].includes(event.key)) return;
    const next = all.length ? goal(event.key, at < 0 && event.key === "ArrowUp" ? 0 : at, all.length) : undefined;
    if (next === undefined) return;
    event.preventDefault();
    all[next]?.focus();
  };
  return (
    <div ref={box} className="menu" onKeyDown={onKeyDown}>
      {field}
      {says.length > 0 && (
        <div id={told}>
          {says.map((one) => (
            <h3 key={one}>{one}</h3>
          ))}
        </div>
      )}
      <div ref={list} className="l" role="menu" aria-label={name} aria-describedby={says.length ? told : undefined}>
        {lines.map((line, at) =>
          line === "between" ? (
            <hr key={at} />
          ) : (
            <button key={line.id} type="button" role="menuitem" tabIndex={-1} onClick={() => onChoose(line.id)}>
              <Inside line={line} />
            </button>
          ),
        )}
      </div>
    </div>
  );
}

/** The box for the address of a link. */
export function Address({ start, onSave }: { start: string; onSave: (words: string) => boolean }) {
  const box = useRef<HTMLInputElement>(null);
  const [isWrong, setWrong] = useState(false);
  const why = useId();
  useEffect(() => {
    box.current?.select();
  }, []);
  return (
    <>
      <input
        ref={box}
        type="text"
        defaultValue={start}
        placeholder="https://"
        aria-label="Address of the link"
        aria-invalid={isWrong}
        aria-describedby={isWrong ? why : undefined}
        autoFocus
        onChange={() => setWrong(false)}
        onKeyDown={(event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          setWrong(!onSave(event.currentTarget.value));
        }}
      />
      {isWrong && (
        <p id={why} role="alert">
          This is no address of a web page or an e-mail.
        </p>
      )}
    </>
  );
}
