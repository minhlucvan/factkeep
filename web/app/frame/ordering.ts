import { useEffect, useLayoutEffect, useRef, useState, type DragEvent, type KeyboardEvent, type LiHTMLAttributes } from "react";

import type { ChangedCollection, Places } from "../../client/shapes.ts";
import type { View } from "../../views/view.ts";
import { belowOf, placesIn } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { placed, step, toOther, wayBack, type Goes } from "./order.ts";

type Listed = Places["places"][number];
type Own = { place: string; after: string; all: readonly Listed[] | undefined; isHere: (one: Listed, at: number) => boolean; nameOf: (key: string) => string; isTop: boolean };
/** Where a page would go if it were let go now. */
export type Over = { key: string; isAfter: boolean };
export type Moves = Pick<LiHTMLAttributes<HTMLLIElement>, "onDragStart" | "onDragOver" | "onDragLeave" | "onDrop" | "onDragEnd" | "onKeyDown">;

/** Whoever may write puts the pages of a place in order, for everybody: with the mouse, or with Alt and an arrow key on
 * a page. The pages stand in their new order at once, and the server hears of one move after the other. */
export function useOrdering({ place, after, all, isHere, nameOf, isTop }: Own): { shown: readonly (readonly [Listed, number])[]; movesOf: (key: string) => Moves | undefined; over: Over | undefined } {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [ahead, setAhead] = useState<{ keys: readonly string[]; from: unknown; left: number }>();
  const [dragged, setDragged] = useState<string>();
  const [over, setOver] = useState<Over>();
  const sending = useRef<Promise<unknown>>(Promise.resolve());
  const moved = useRef<HTMLLIElement>(undefined);

  // An answer that came after the last move knows better.
  const isAhead = ahead !== undefined && (ahead.left > 0 || ahead.from === all);
  const every = !all ? [] : isAhead ? inThis(all, ahead.keys) : all;
  const newest = useRef({ all, every, isHere });
  useEffect(() => {
    newest.current = { all, every, isHere };
  });
  // A page that is moved in the document loses the keyboard.
  useLayoutEffect(() => {
    const item = moved.current;
    moved.current = undefined;
    if (document.activeElement === document.body) item?.querySelector("a")?.focus();
  });

  const touched = [placesIn(place, after), placesIn(place), ...(place ? [belowOf(place)] : [])];
  const send = async (id: string, goes: Goes, saw?: number): Promise<number | undefined> => {
    const what = { put: { page: id, after: goes.after } };
    const done = await space.act<ChangedCollection<View>>("/v1/do/collection.change", { ...(place && { in: place }), ...(saw !== undefined && { saw }), what }, touched);
    return done.saw;
  };
  const move = (key: string, goes: Goes | undefined): void => {
    const { every: now, isHere } = newest.current;
    const id = now.find((one) => one.key === key)?.page?.id;
    if (!goes || !id) return;
    const back = wayBack(now.filter(isHere), key, isTop);
    const keys = placed(now, key, goes);
    newest.current = { ...newest.current, every: inThis(now, keys) };
    setAhead((was) => ({ keys, from: undefined, left: (was?.left ?? 0) + 1 }));
    sending.current = sending.current.then(async () => {
      try {
        const saw = await send(id, goes);
        const at = keys.indexOf(key);
        say({
          says: at > 0 ? `${nameOf(key)} stands after ${nameOf(keys[at - 1] ?? "")} now, for everybody.` : `${nameOf(key)} stands first now, for everybody.`,
          ...(back && saw !== undefined && { undo: () => void undo(key, id, back, saw) }),
        });
        setAhead((was) => was && { ...was, from: newest.current.all, left: was.left - 1 });
      } catch (error) {
        tell(whyOf(error));
        // What the server refused stands nowhere, and what was moved after it is asked again too.
        setAhead((was) => was && { keys: (newest.current.all ?? []).map((one) => one.key), from: newest.current.all, left: was.left - 1 });
      }
    });
  };

  // The server refuses if someone changed this list meanwhile, and says so.
  const undo = async (key: string, id: string, back: Goes, saw: number) => {
    try {
      await send(id, back, saw);
      say({ says: `${nameOf(key)} stands where it stood before.` });
    } catch (error) {
      tell(whyOf(error));
    }
  };

  const seen = () => newest.current.every.filter(newest.current.isHere);
  const onKeyDown = (key: string, event: KeyboardEvent<HTMLLIElement>): void => {
    const by = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : undefined;
    if (!by || !event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || !isOf(event)) return;
    event.preventDefault();
    moved.current = event.currentTarget;
    move(key, step(seen(), key, by, isTop));
  };
  const where = (key: string, event: DragEvent<HTMLLIElement>): Over | undefined => {
    if (dragged === undefined) return undefined;
    const row = (event.currentTarget.firstElementChild ?? event.currentTarget).getBoundingClientRect();
    const isAfter = event.clientY > (row.top + row.bottom) / 2;
    return toOther(seen(), dragged, key, isAfter, isTop) && { key, isAfter };
  };
  const end = () => {
    setDragged(undefined);
    setOver(undefined);
  };
  const movesOf = (key: string): Moves => ({
    onKeyDown: (event) => onKeyDown(key, event),
    onDragStart: (event) => {
      if (!isOf(event) || !seen().find((one) => one.key === key)?.page?.id) return;
      event.dataTransfer.effectAllowed = "move";
      setDragged(key);
    },
    onDragOver: (event) => {
      if (dragged === undefined) return;
      const at = where(key, event);
      if (at) event.preventDefault();
      if (at?.key !== over?.key || at?.isAfter !== over?.isAfter) setOver(at);
    },
    onDragLeave: (event) => {
      if (!(event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget))) setOver((now) => (now?.key === key ? undefined : now));
    },
    onDrop: (event) => {
      const at = where(key, event);
      if (dragged === undefined || !at) return;
      event.preventDefault();
      move(dragged, toOther(seen(), dragged, key, at.isAfter, isTop));
      end();
    },
    onDragEnd: end,
  });
  const shown = every.flatMap((one, at) => (isHere(one, at) ? [[one, at] as const] : []));
  return { shown, over, movesOf: (key) => (space.me.role === "read" ? undefined : movesOf(key)) };
}

/** Whether this began in this row, and not in one of the pages inside it. */
const isOf = (event: { target: EventTarget; currentTarget: HTMLLIElement }): boolean => event.target instanceof Element && event.target.closest("li") === event.currentTarget;

/** These places in the order of the keys. What is new since stands where the server has it, after the one before it. */
function inThis(all: readonly Listed[], keys: readonly string[]): readonly Listed[] {
  const at = new Map(keys.map((key, place) => [key, place]));
  let last = -1;
  const places = new Map(all.map((one) => [one.key, (last = at.get(one.key) ?? last + 0.5)]));
  return [...all].sort((one, two) => (places.get(one.key) ?? 0) - (places.get(two.key) ?? 0));
}
