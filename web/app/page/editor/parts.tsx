import type { Editor } from "@tiptap/core";
import { closeHistory, undo } from "@tiptap/pm/history";
import type { Command } from "@tiptap/pm/state";
import { useEffect, useLayoutEffect, useReducer, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { front } from "../../front.ts";
import { toPage } from "../../heights.ts";
import { type By, keys, useCommands } from "../../keys.ts";
import { useTelling } from "../../using.tsx";
import { many } from "../../words.ts";
import { remove } from "./acts.ts";
import { carrying, chosenParts, go, letGo, nextWider, pickUp, take, wordsIn, writeIn } from "./parts.ts";
import { shownIn } from "./tabs.ts";

/** So far the bar stays from the edges of what one sees. */
const EDGE = 10;

/** What can be done with whole parts of the text, by keys or with the bar below them. */
export function Parts({ editor, onSettled }: { editor: Editor; onSettled: () => void }) {
  const { view } = editor;
  const { say } = useTelling();
  const bar = useRef<HTMLDivElement>(null);
  const [, draw] = useReducer((count: number) => count + 1, 0);
  /** What carries them, as long as they are carried, and how far they are from where they were. */
  const [carried, setCarried] = useState<{ act: ReturnType<typeof pickUp>; isMoved: boolean }>();
  const now = chosenParts(editor.state);
  const isCarried = carried !== undefined;
  const settles = useRef(onSettled);
  useEffect(() => void (settles.current = onSettled));
  // Putting back leaves no version behind, so nothing is saved on the way.
  useLayoutEffect(() => {
    if (!isCarried) return;
    carrying.add(view);
    return () => {
      carrying.delete(view);
      settles.current();
    };
  }, [isCarried, view]);
  const isOn = now !== undefined;
  const host = view.dom.closest<HTMLElement>("#beside, #scroll") ?? document.body;
  const run = (act: Command) => act(editor.state, view.dispatch);

  useEffect(() => {
    front.words = wordsIn(editor.state);
  });
  useEffect(() => () => void (front.words = ""), []);
  useEffect(() => {
    if (!isOn) return setCarried(undefined);
    bar.current?.focus({ preventScroll: true });
    // A press somewhere else lets go. What was opened from here does not.
    const press = ({ target }: PointerEvent) => {
      if (target instanceof Element && !target.closest("#parts, #grip, #keys, .toast, [role=dialog], [role=menu]")) letGo(editor.state, view.dispatch);
    };
    host.addEventListener("scroll", draw);
    document.addEventListener("pointerdown", press);
    return () => {
      host.removeEventListener("scroll", draw);
      document.removeEventListener("pointerdown", press);
    };
  }, [isOn]);
  useLayoutEffect(() => {
    const own = bar.current;
    const last = now && (view.nodeDOM(editor.state.selection.$to.posAtIndex(now.to - 1, 0)) as HTMLElement | null);
    if (!own || !last) return;
    const [part, box] = [last.getBoundingClientRect(), own.getBoundingClientRect()];
    const lowest = (document.getElementById("keys")?.getBoundingClientRect().top ?? innerHeight) - box.height - EDGE;
    own.style.left = `${Math.max(EDGE, Math.min(part.left, innerWidth - box.width - EDGE))}px`;
    own.style.top = `${Math.max(EDGE, Math.min(part.bottom + EDGE, lowest))}px`;
  });
  const shows = (at: number) => (view.nodeDOM(editor.state.doc.resolve(0).posAtIndex(at, 0)) as Element | null)?.scrollIntoView({ block: "nearest" });

  /** Whether the keyboard is in this text or in nothing, and not in a list or beside it. */
  const isHere = (): boolean => {
    const on = document.activeElement;
    if (!on || on === document.body || bar.current?.contains(on)) return host.id !== "beside" || on !== document.body;
    return host.contains(on) && on.closest("[data-list]") === null && (host.id === "beside" || on.closest("#beside, #pan") === null);
  };
  const onlyHere = (does: (by: By) => unknown) => (by: By) => (by === "key" && !isHere() ? false : does(by));
  /** The part where the cursor was, or the first one that one sees if that is out of sight. */
  const begin = () => {
    const { from, to } = shownIn(editor.state);
    const isSeen = (at: number) => {
      const box = (view.nodeDOM(editor.state.doc.resolve(0).posAtIndex(at, 0)) as Element | null)?.getBoundingClientRect();
      return box !== undefined && box.bottom > 60 && box.top < innerHeight - 60;
    };
    const own = editor.state.selection.$from.index(0);
    const seen = own >= from && own < to && isSeen(own) ? own : Array.from({ length: to - from }, (_, at) => from + at).find(isSeen);
    run(take(seen ?? own));
  };
  const step = (by: -1 | 1, takesIn = false) => {
    if (!now) return false;
    const isDone = carried ? run(carried.act(by)) : run(go(by, takesIn));
    if (isDone && carried) setCarried({ ...carried, isMoved: true });
    const next = chosenParts(editor.state);
    if (next) shows(by < 0 ? next.from : next.to - 1);
    return undefined;
  };
  const write = () => {
    run(writeIn);
    view.focus();
  };
  const drop = () => {
    if (!carried) return;
    run((state, dispatch) => (dispatch?.(closeHistory(state.tr)), true));
    setCarried(undefined);
    if (carried.isMoved) say({ says: "Moved", undo: takesBack() });
  };
  const back = () => {
    if (carried) {
      if (carried.isMoved) run(undo);
      return setCarried(undefined);
    }
    run(letGo);
    toPage();
    return undefined;
  };
  /** Takes the last step back, as long as nobody wrote since. */
  const takesBack = () => {
    const { doc } = editor.state;
    return () => {
      if (!editor.isDestroyed && editor.state.doc.eq(doc)) run(undo);
      else say({ says: "The text changed since then. Undo in the text goes back step by step" });
    };
  };
  const erase = () => {
    if (!now) return;
    const count = now.to - now.from;
    remove(editor.state, (tr) => view.dispatch(closeHistory(tr)));
    say({ says: count > 1 ? `${count} parts deleted` : "Deleted", undo: takesBack() });
    run(take(now.from));
    bar.current?.focus({ preventScroll: true });
  };
  const isOnButton = () => document.activeElement instanceof HTMLButtonElement;
  useCommands({
    ...(!carried && { part: onlyHere(() => (now ? run(nextWider) : begin())) }),
    ...(now && {
      down: onlyHere(() => step(1)),
      up: onlyHere(() => step(-1)),
      back: (by) => (by === "key" && (!isHere() || (keys.target !== document.activeElement && keys.target !== document.body)) ? false : back()),
    }),
    ...(now && !carried && { "part-more": onlyHere(() => step(1, true)), "part-less": onlyHere(() => step(-1, true)), "part-edit": onlyHere(() => write()), "part-move": onlyHere(() => setCarried({ act: pickUp(), isMoved: false })), "part-delete": onlyHere(() => erase()), "part-enter": (by) => (by === "key" && (!isHere() || isOnButton()) ? false : write()) }),
    ...(carried && { "part-put": (by) => (by === "key" && (!isHere() || isOnButton()) ? false : drop()) }),
  });

  // Outside of the text the last thing done in it is taken back too, if nothing else was done since.
  const [written, count] = useReducer((count: number) => count + 1, 0);
  useEffect(() => {
    const changed = ({ transaction }: { transaction: { docChanged: boolean; getMeta: (name: string) => unknown } }) => {
      if (transaction.docChanged && transaction.getMeta("addToHistory") !== false) count();
    };
    editor.on("transaction", changed);
    return () => void editor.off("transaction", changed);
  }, [editor]);
  useEffect(() => {
    if (!written) return;
    return keys.can("undo", () => (editor.isDestroyed || !undo(editor.state) ? false : void run(undo)));
  }, [editor, written]);

  if (!now) return null;
  const size = now.to - now.from;
  const does = (id: string, name: string, isMain = false) => (
    <button type="button" className={isMain ? "main" : undefined} data-command={id} onClick={() => keys.run(id, "click")}>
      {name}
    </button>
  );
  const copy = (isCut: boolean) => (event: React.ClipboardEvent) => {
    const { dom, text } = view.serializeForClipboard(editor.state.selection.content());
    event.preventDefault();
    event.clipboardData.setData("text/html", dom.innerHTML);
    event.clipboardData.setData("text/plain", text);
    if (isCut) erase();
  };
  return createPortal(
    <div id="parts" ref={bar} role="toolbar" aria-label={carried ? "Move the selected parts" : `${many(size, "part")} selected`} tabIndex={-1} data-carries={carried ? "" : undefined} onCopy={copy(false)} onCut={copy(true)}>
      {carried ? (
        <>
          {does("up", "Up")}
          {does("down", "Down")}
          {does("part-put", "Put it here", true)}
          {does("back", "Cancel")}
        </>
      ) : (
        <>
          {does("part-edit", "Edit")}
          {does("part-move", "Move")}
          {does("hand", "Hand over")}
          {does("part-delete", "Delete")}
          {does("back", "Cancel")}
        </>
      )}
      <span className="unseen" role="status">
        {many(size, "part")} selected: {wordsIn(editor.state).slice(0, 120)}
      </span>
    </div>,
    document.body,
  );
}
