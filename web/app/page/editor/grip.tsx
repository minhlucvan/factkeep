import type { Editor } from "@tiptap/core";
import { TextSelection } from "@tiptap/pm/state";
import { useEffect, useLayoutEffect, useRef, useState, type PointerEvent as Pressed } from "react";
import { createPortal } from "react-dom";

import { carry, chooseOnly, duplicate, insert, kindOf, move, placeOf, remove, setTone, turnInto, type BlockName, BLOCKS, type Kind } from "./acts.ts";
import { isColor, type Color } from "../../../design/tile.tsx";
import { COLORS } from "../../icon.ts";
import { turns } from "./bubble.tsx";
import { Choices, type Line, type Spot } from "./menu.tsx";
import { chosenParts, take } from "./parts.ts";
import { LOST } from "./pasting.ts";
import { isLostIn } from "./schema.ts";
import { shownIn } from "./tabs.ts";

/** So far left of the text is the handle, and so far beside the page may the pointer be. */
const [LEFT, REACH] = [44, 20];
/** A press that moves less is no dragging. */
const STILL = 5;

/** Which part lies at this height, with a little room around it. */
export function partAt(rows: readonly { top: number; bottom: number }[], y: number): number | undefined {
  const at = rows.findIndex(({ top, bottom }) => y >= top - 2 && y <= bottom + 2);
  return at < 0 ? undefined : at;
}
/** Before which part something is put that is let go at this height. Only the parts of the shown tab have one: `from` this
 * number to before `to`. */
export function gapAt(rows: readonly { top: number; bottom: number }[], y: number, from = 0, to = rows.length): number {
  for (let at = from; at < to; at++) if (y < (rows[at]!.top + rows[at]!.bottom) / 2) return at;
  return to;
}

/** What can be done to the part with this number. `tone` is the colour of a box. */
export function linesFor(count: number, at: number, first: number, canTurn: boolean, tone?: Color): Line[] {
  return [
    ...(canTurn ? [{ id: "turn", name: "Turn into", sign: "text" as const }] : []),
    ...(tone ? [{ id: "tone", name: "Colour", swatch: tone }] : []),
    { id: "double", name: "Duplicate", sign: "doc" },
    ...(at > first ? [{ id: "up", name: "Move up" }] : []),
    ...(at < count - 1 ? [{ id: "down", name: "Move down" }] : []),
    "between",
    { id: "remove", name: "Delete", sign: "trash" },
  ];
}

/** The colours of a box. None is the grey ground that it has by itself. */
export const tones = (now: Color): Line[] => [{ id: "grey", name: "None" }, ...Object.entries(COLORS).map(([id, name]) => ({ id: `tone:${id}`, name, swatch: id as Color, isChosen: id === now }))];

type Opened = { at: number; spot: Spot; step?: "turn" | "tone" | undefined };

/** The handle beside a part: a press opens its menu, dragging moves it, and the plus puts something below it.
 * `opens` is the number of a part whose menu a key asks for. */
export function Grip({ editor, opens, onOpened, say }: { editor: Editor; opens: number | undefined; onOpened: () => void; say: (words: string) => void }) {
  const grip = useRef<HTMLDivElement>(null);
  const drop = useRef<HTMLDivElement>(null);
  const [over, setOver] = useState<number>();
  const [menu, setMenu] = useState<Opened>();
  const [target, setTarget] = useState<number>();
  const [isAdding, setAdding] = useState<Spot>();
  const pressed = useRef<{ from: number; y: number; moves: boolean }>(undefined);
  const { view } = editor;
  const doc = editor.state.doc;
  // The handle stands beside the page, in what scrolls. In the page it would keep the page touched.
  const page = view.dom.closest("#page") ?? view.dom;
  const scroll = view.dom.closest<HTMLElement>("#scroll") ?? document.body;
  const { from: first, to: last } = shownIn(editor.state);
  const elements = () => Array.from({ length: doc.childCount }, (_, at) => view.nodeDOM(placeOf(doc, at)) as HTMLElement | null);
  const rows = () => elements().map((one) => one?.getBoundingClientRect() ?? new DOMRect());

  useEffect(() => {
    const look = (event: PointerEvent) => {
      if (pressed.current || !editor.isEditable || event.pointerType === "touch" || grip.current?.contains(event.target as Node)) return;
      const { left, right } = page.getBoundingClientRect();
      const at = event.clientX < left - REACH || event.clientX > right ? undefined : partAt(rows(), event.clientY);
      if (at !== undefined) setOver(at);
    };
    scroll.addEventListener("pointermove", look);
    return () => scroll.removeEventListener("pointermove", look);
  });
  useLayoutEffect(() => {
    const own = grip.current;
    const part = over === undefined ? undefined : elements()[over];
    const from = own?.offsetParent;
    if (!own || !part || !from) return;
    // Out of the way first. Below the page it would bring up a scroll bar, and that moves the part.
    own.style.left = own.style.top = "0";
    const [box, around] = [part.getBoundingClientRect(), from.getBoundingClientRect()];
    own.style.left = `${Math.max(0, box.left - around.left - LEFT)}px`;
    own.style.top = `${box.top - around.top + from.scrollTop + parseFloat(getComputedStyle(part).paddingTop)}px`;
  });
  useLayoutEffect(() => {
    const own = drop.current;
    const from = own?.offsetParent;
    if (!own || !from || target === undefined) return;
    own.style.left = own.style.top = "0";
    const all = rows();
    const box = target < last ? all[target] : all[last - 1];
    if (!box) return;
    const around = from.getBoundingClientRect();
    own.style.left = `${box.left - around.left}px`;
    own.style.width = `${box.width}px`;
    own.style.top = `${(target < last ? box.top : box.bottom) - around.top + from.scrollTop - 1}px`;
  });
  useEffect(() => {
    if (opens === undefined) return;
    onOpened();
    const box = rows()[opens];
    if (!box) return;
    setOver(opens);
    setMenu({ at: opens, spot: { left: box.left, top: box.top, bottom: box.bottom } });
  }, [opens]);

  const dispatch = view.dispatch;
  /** Whoever has parts selected goes on with them, and everybody else writes. */
  const goesOn = () => (chosenParts(editor.state) ? document.getElementById("parts")?.focus({ preventScroll: true }) : view.focus());
  const add = () => {
    if (over === undefined) return;
    const part = doc.child(over);
    const at = placeOf(doc, over);
    const { tr, schema } = editor.state;
    const isEmpty = part.type.name === "paragraph" && !part.childCount;
    const place = isEmpty ? at : at + part.nodeSize;
    if (!isEmpty) tr.insert(place, schema.nodes["paragraph"]!.create());
    tr.insertText("/", place + 1);
    dispatch(tr.setSelection(TextSelection.create(tr.doc, place + 2)).scrollIntoView());
    view.focus();
  };
  const press = (event: Pressed<HTMLButtonElement>) => {
    if (over === undefined) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    pressed.current = { from: over, y: event.clientY, moves: false };
  };
  const drag = (event: Pressed<HTMLButtonElement>) => {
    const own = pressed.current;
    if (!own || (!own.moves && Math.abs(event.clientY - own.y) < STILL)) return;
    own.moves = true;
    setTarget(gapAt(rows(), event.clientY, first, last));
  };
  const letGo = (event: Pressed<HTMLButtonElement>) => {
    const own = pressed.current;
    pressed.current = undefined;
    setTarget(undefined);
    if (!own) return;
    const taken = chosenParts(editor.state);
    const isTaken = taken !== undefined && own.from >= taken.from && own.from < taken.to;
    if (!own.moves) {
      if (!isTaken || event.shiftKey) take(own.from, event.shiftKey)(editor.state, dispatch);
      return event.shiftKey ? undefined : setMenu({ at: own.from, spot: event.currentTarget.getBoundingClientRect() });
    }
    const [from, end] = isTaken ? [taken.from, taken.to] : [own.from, own.from + 1];
    carry(from, gapAt(rows(), event.clientY, first, last), end)(editor.state, dispatch);
    setOver(undefined);
    goesOn();
  };
  const act = (id: string) => {
    if (!menu) return;
    if (id === "turn" || id === "tone") return setMenu({ ...menu, step: id });
    setMenu(undefined);
    if (menu.step === "tone") {
      const color = id.replace("tone:", "");
      if (isColor(color)) setTone(menu.at, color)(editor.state, dispatch);
      return goesOn();
    }
    chooseOnly(menu.at)(editor.state, dispatch);
    const all = { double: duplicate, up: move(-1), down: move(1), remove }[id];
    if (id === "double" && doc.maybeChild(menu.at) && isLostIn(doc.child(menu.at).content)) say(LOST);
    if (all) all(editor.state, dispatch);
    else if (kindOf(editor.state) !== id) turnInto(id as Kind)(editor.state, dispatch);
    goesOn();
  };
  const part = menu && doc.maybeChild(menu.at);
  const canTurn = !!part && !part.isAtom && part.type.name !== "table";
  const tone = part?.type.name === "callout" ? (part.attrs["tone"] as Color) : undefined;
  return (
    <>
      {createPortal(
        <>
          <div ref={grip} id="grip" hidden={!editor.isEditable || over === undefined || over < first || over >= last}>
            <button type="button" id="add" tabIndex={-1} aria-label="Insert a block below" onClick={add}>
              <svg className="i" viewBox="0 0 24 24" aria-hidden="true">
                <path d="M12 5v14M5 12h14" />
              </svg>
            </button>
            <button type="button" id="drag" tabIndex={-1} aria-label="Move this block, or open its menu" aria-haspopup="menu" aria-expanded={menu !== undefined} onPointerDown={press} onPointerMove={drag} onPointerUp={letGo} onPointerCancel={() => (pressed.current = undefined, setTarget(undefined))}>
              <svg className="i" viewBox="0 0 24 24" aria-hidden="true">
                <path strokeWidth="2.6" d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01" />
              </svg>
            </button>
          </div>
          <div ref={drop} id="drop" hidden={target === undefined} />
        </>,
        scroll,
      )}
      {menu && (
        <Choices
          name={{ turn: "Turn into", tone: "Colour", none: "This block" }[menu.step ?? "none"]}
          lines={menu.step === "turn" ? turns : menu.step && tone ? tones(tone) : linesFor(last, menu.at, first, canTurn, tone)}
          spot={menu.spot}
          onChoose={act}
          onClose={() => {
            setMenu(undefined);
            goesOn();
          }}
        />
      )}
      {editor.isEditable && (
        <button type="button" id="plus" aria-label="Insert a block" aria-haspopup="menu" onClick={(event) => setAdding(event.currentTarget.getBoundingClientRect())}>
          <svg className="i" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
      )}
      {isAdding && (
        <Choices
          name="Insert a block"
          lines={BLOCKS}
          spot={isAdding}
          onClose={() => {
            setAdding(undefined);
            view.focus();
          }}
          onChoose={(id) => {
            setAdding(undefined);
            const { from } = editor.state.selection;
            insert(id as BlockName, { from, to: from })(editor.state, dispatch);
            view.focus();
          }}
        />
      )}
    </>
  );
}
