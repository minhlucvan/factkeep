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
import { Say } from "../say.tsx";
import { MOST_ASKED, type Suggestion } from "../suggested.ts";
import { remove } from "./acts.ts";
import { carrying, chosenParts, go, letGo, nextWider, pickUp, take, wordsIn, writeIn } from "./parts.ts";
import { Suggested, type Suggesting } from "./suggested.tsx";
import { elementOf, foundIn, takeIn, wordsAsked } from "./suggesting.ts";
import { shownIn } from "./tabs.ts";

/** So far the bar stays from the edges of what one sees. */
const EDGE = 10;
const PAGE_WAITS = "Let go of the text first. Then this key is about the page";

/** What can be done with whole parts of the text, by keys or with the bar below them. */
export function Parts({ editor, onSettled, suggesting }: { editor: Editor; onSettled: () => void; suggesting?: Suggesting | undefined }) {
  const { view } = editor;
  const { say } = useTelling();
  const bar = useRef<HTMLDivElement>(null);
  const [, draw] = useReducer((count: number) => count + 1, 0);
  /** What carries them, as long as they are carried, and how far they are from where they were. */
  const [carried, setCarried] = useState<{ act: ReturnType<typeof pickUp>; isMoved: boolean }>();
  const now = chosenParts(editor.state);
  const [isAsking, setAsking] = useState(false);
  /** What an agent was asked about something of what is selected, and what it answered. An answer comes first. */
  const asked = now ? foundIn(editor.state).filter(({ from, to }) => from < now.to && to > now.from) : [];
  const place = asked.find(({ hasAnswer }) => hasAnswer) ?? asked[0];
  const suggestion = place?.hasAnswer ? suggesting?.all.find(({ thread }) => thread === place.thread) : undefined;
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
    if (!isOn) {
      setAsking(false);
      return setCarried(undefined);
    }
    bar.current?.focus({ preventScroll: true });
    // A press somewhere else lets go. What was opened from here does not.
    const press = ({ target }: PointerEvent) => {
      if (target instanceof Element && !target.closest("#parts, #grip, #keys, [role=status], [role=dialog], [role=menu], [role=listbox], [data-suggested]")) letGo(editor.state, view.dispatch);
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
    // What an agent suggests is read before anything is done with it, so the bar stands below that.
    const below = place && place.to >= now.to ? elementOf(editor.state, place.thread) : undefined;
    const [part, box] = [(below ?? last).getBoundingClientRect(), own.getBoundingClientRect()];
    const lowest = (document.getElementById("keys")?.getBoundingClientRect().top ?? innerHeight) - box.height - EDGE;
    own.style.left = `${Math.max(EDGE, Math.min(part.left, innerWidth - box.width - EDGE))}px`;
    own.style.top = `${Math.max(EDGE, Math.min(part.bottom + EDGE, lowest))}px`;
  });
  // Whoever waits for an answer about what is selected sees it, also if it comes below the edge.
  const waited = place ? `${place.thread} ${place.hasAnswer}` : "";
  useEffect(() => {
    const thread = waited.split(" ")[0];
    if (thread) elementOf(editor.state, thread)?.scrollIntoView({ block: "nearest" });
  }, [editor, waited]);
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
  /** Who is asked is whoever is likely to answer first, unless the words name somebody. */
  const ask = async (wish: string, mentions: string[]) => {
    const about = wordsAsked(editor.state);
    if (!about) say({ says: "Only words can be changed so. Select a part that has nothing else" });
    else if (about.length > MOST_ASKED) say({ says: "That is too long for one question. Select fewer parts" });
    else if (await suggesting?.ask(wish, about, mentions)) {
      setAsking(false);
      bar.current?.focus({ preventScroll: true });
      return true;
    }
    return false;
  };
  const accept = ({ thread, answer }: Suggestion) => {
    if (!answer?.doc || !run(takeIn(thread, answer.doc, answer.links))) return say({ says: "The words changed since then, so nothing was replaced" });
    const undoes = takesBack();
    say({
      says: "Changed",
      undo: () => {
        undoes();
        void suggesting?.end(thread, false);
      },
    });
    bar.current?.focus({ preventScroll: true });
    return void suggesting?.end(thread);
  };
  const keep = async ({ thread, answer }: Suggestion) => {
    if (await suggesting?.end(thread)) say({ says: answer ? "Kept as it was" : "Nobody looks for other words any more", undo: () => void suggesting?.end(thread, false) });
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
    ...(now && !carried && suggesting && !place && { "part-ask": onlyHere(() => setAsking(true)) }),
    ...(suggestion && !carried && { "part-take": onlyHere(() => accept(suggestion)), "part-keep": onlyHere(() => void keep(suggestion)) }),
    // With parts selected, a yes or a no is about these, and never about the page.
    ...(now && { yes: onlyHere(() => say({ says: PAGE_WAITS })), different: onlyHere(() => say({ says: PAGE_WAITS })) }),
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

  const suggested = suggesting && <Suggested editor={editor} suggesting={suggesting} inBar={suggestion?.thread} onTake={accept} onKeep={(one) => void keep(one)} />;
  if (!now) return suggested;
  const size = now.to - now.from;
  const does = (id: string, name: string, isMain = false) => (
    <button type="button" className={isMain ? "main" : undefined} data-command={id} onClick={() => keys.run(id, "click")}>
      {name}
    </button>
  );
  const copy = (isCut: boolean) => (event: React.ClipboardEvent) => {
    const { dom, text } = view.serializeForClipboard(editor.state.selection.content());
    event.preventDefault();
    event.clipboardData.setData("text/html", new XMLSerializer().serializeToString(dom));
    event.clipboardData.setData("text/plain", text);
    if (isCut) erase();
  };
  return (
    <>
      {suggested}
      {createPortal(
    <div id="parts" ref={bar} role="toolbar" aria-label={carried ? "Move the selected parts" : `${many(size, "part")} selected`} tabIndex={-1} data-carries={carried ? "" : undefined} onCopy={copy(false)} onCut={copy(true)}>
      {carried ? (
        <>
          {does("up", "Up")}
          {does("down", "Down")}
          {does("part-put", "Put it here", true)}
          {does("back", "Cancel")}
        </>
      ) : isAsking && suggesting ? (
        <div
          className="wish"
          onKeyDown={(event) => {
            if (event.key !== "Escape" || event.nativeEvent.isComposing) return;
            event.preventDefault();
            event.stopPropagation();
            setAsking(false);
            bar.current?.focus({ preventScroll: true });
          }}
        >
          <Say id={suggesting.page} box="other words" name="What should be different?" hint="Shorter, in Vietnamese, as a list…" me={suggesting.me} who={suggesting.who} takes onSend={ask} />
        </div>
      ) : (
        <>
          {suggestion && does("part-take", "Take it", true)}
          {suggestion && does("part-keep", "Keep mine")}
          {suggesting && !place && does("part-ask", "Change with AI", true)}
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
      )}
    </>
  );
}
