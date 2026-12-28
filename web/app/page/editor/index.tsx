import { Editor, type NodeViewRenderer } from "@tiptap/core";
import { useEffect, useId, useReducer, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { HiddenNotes } from "../../../design/notes.tsx";
import { Asking, type Make } from "./asking.tsx";
import { Both, BothTitles, NotSaved } from "./both.tsx";
import { Bubble } from "./bubble.tsx";
import { Grip } from "./grip.tsx";
import { atWords, LAID, plugins, type First } from "./keys.ts";
import { hereAt, hereIn, type Here } from "./here.ts";
import { askedBy, Leading, type Asked, type Known } from "./leading.tsx";
import { came } from "./came.ts";
import { drawn, itemView, toggleView } from "./looks.ts";
import { areShown, notesIn, showNotes } from "./notes.ts";
import { useTold } from "./open.ts";
import { pasting } from "./pasting.ts";
import { whyOf } from "../../words.ts";
import { PARTS, schema } from "./schema.ts";
import type { Writing } from "./writing.ts";

export { storedAs, useTold, writingOf } from "./open.ts";
export type { Writing } from "./writing.ts";

const VIEWS: Record<string, NodeViewRenderer> = { listItem: itemView, toggle: toggleView };
const DRAWN = PARTS.map((part) => {
  const view = VIEWS[part.name];
  return view ? part.extend({ addNodeView: () => view }) : part;
});

/** What this person wrote, for as long as it is not saved and they cannot write here any more. */
export function Left({ writing }: { writing: Writing }) {
  const { is, clash, titles } = useTold(writing);
  // Whoever locks their own page saves first, and that takes a moment.
  if (writing.isSaved || ((is === "waits" || is === "sends") && !clash && !titles)) return null;
  const { unsaved } = writing;
  return (
    <NotSaved parts={unsaved}>
      <b>What you wrote last is not saved,</b> and nobody can write here now. {unsaved.length > 0 ? "Copy it from here if you need it." : titles ? `Your title was “${titles.mine}”.` : "It was a change without words of its own."}
    </NotSaved>
  );
}

/** The text of a page, to read and to write in. The elements and classes are those of the approved design, so that its
 * styles fit. `writingOf` makes the `writing`, which saves by itself, and says with `useTold` how far it is. `say` gets a line
 * for the person, such as after pasting. `onMake` makes a page below this one, and `onOpen` opens the page that a link such
 * as `[[Name]]` means. With `opensAll` no part is closed at first, such as while someone is asked for a yes. */
export function PageText({ writing, writes, say, onMake, onOpen, onAsk, opensAll = false, known, onGo }: { writing: Writing; writes: boolean; say: (words: string) => void; onMake: Make; onOpen: (link: string) => void; onAsk?: (words: string) => void; opensAll?: boolean; known: Known; onGo: (page: { key: string; opens: boolean }) => void }) {
  const { clash, titles, is, why } = useTold(writing);
  const speak = useRef(say);
  const opener = useRef(onOpen);
  const isAll = useRef(opensAll);
  const knows = useRef(known);
  const [asked, setAsked] = useState<Asked>();
  useEffect(() => {
    speak.current = say;
    opener.current = onOpen;
    isAll.current = opensAll;
    knows.current = known;
  });
  const place = useRef<HTMLDivElement>(null);
  const first = useRef<First>({ current: undefined }).current;
  const [editor, setEditor] = useState<Editor>();
  const [opens, setOpens] = useState<number>();
  const [, draw] = useReducer((count: number) => count + 1, 0);
  const help = useId();
  useEffect(() => {
    if (!place.current) return;
    /** Says what stands here, or follows it. */
    const follow = (here: Here | undefined): boolean => {
      if (!here) return false;
      const { left, top, bottom } = made.view.coordsAtPos(here.from);
      const asked = askedBy(here, { left, top, bottom }, knows.current);
      if (asked) setAsked(asked);
      else if (here.link !== undefined) opener.current(here.link);
      return asked !== undefined || here.link !== undefined;
    };
    const made: Editor = new Editor({
      element: place.current,
      // It would make a second one for itself, and no part or key of the one would then fit the other.
      onBeforeCreate: ({ editor }) => {
        editor.schema = schema;
      },
      content: writing.doc.toJSON(),
      editable: writes,
      extensions: DRAWN,
      injectCSS: false,
      enableInputRules: false,
      enablePasteRules: false,
      enableCoreExtensions: { keymap: false },
      editorProps: {
        attributes: { "aria-label": "Text of the page", "aria-describedby": help, ...(writes ? { role: "textbox", "aria-multiline": "true" } : { role: "document" }) },
        handleClickOn(view, _, node, at, event) {
          if (node.type.name !== "mention" || event.button) return false;
          return follow(hereAt(view.state, at));
        },
        handleClick(view, at, event) {
          const here = event.button ? undefined : hereAt(view.state, at);
          // In a link one writes too, so it needs a key beside the press.
          if (here?.cite === undefined || !(event.target as Element).closest("[data-cite]")) return (event.metaKey || event.ctrlKey) && follow(here);
          return follow({ from: here.from, cite: here.cite });
        },
        handleKeyDown(view, event) {
          if (event.key !== "Enter" || !event.altKey) return false;
          if (follow(hereIn(view.state))) return true;
          setOpens(view.state.selection.$from.index(0));
          return true;
        },
      },
    });
    made.registerPlugin(drawn(() => made.isEditable, () => new Set(knows.current.values.map(({ cite }) => cite))));
    made.registerPlugin(came);
    for (const plugin of plugins(first, () => isAll.current)) made.registerPlugin(plugin);
    made.registerPlugin(pasting((words) => speak.current(words)));
    made.view.dispatch(atWords(made.state));
    const hide = writing.show({
      get state() {
        return made.state;
      },
      get composing() {
        return made.view.composing;
      },
      dispatch: (tr) => made.view.dispatch(tr),
    });
    made.on("transaction", ({ transaction }) => {
      draw();
      if (transaction.docChanged && transaction.getMeta(LAID) !== true) writing.changed();
    });
    const settled = () => writing.settled();
    made.view.dom.addEventListener("compositionend", settled);
    // The keyboard is on its way to something else, and the bar asks where it went.
    made.on("focus", () => setTimeout(draw));
    made.on("blur", () => setTimeout(draw));
    setEditor(made);
    return () => {
      setEditor(undefined);
      hide();
      made.destroy();
    };
  }, [writing, writes]);
  // Others can change a page that was approved, or a value in it, while it is open.
  useEffect(() => {
    if (editor && !editor.isDestroyed) editor.view.dispatch(editor.state.tr);
  }, [editor, opensAll, known.values]);
  const count = editor ? notesIn(editor.state.doc).length : 0;
  const isShown = editor !== undefined && areShown(editor.state);
  return (
    <>
      {editor && count > 0 && <HiddenNotes count={count} isShown={isShown} onTurn={() => editor.view.dispatch(showNotes(editor.state, !isShown))} />}
      {writes && (is === "refused" || is === "away") && (
        <NotSaved parts={[]}>
          {is === "refused" ? (
            <>
              <b>Your last words are not saved.</b> {whyOf(why)} They stay here, and the page tries again when you write on.
            </>
          ) : (
            <>
              <b>Your last words are not saved yet,</b> because no answer came. They stay here, and are saved when the server is back.
            </>
          )}
        </NotSaved>
      )}
      {titles && writes && <BothTitles titles={titles} onChoose={(whose) => writing.chooseTitle(whose)} />}
      {clash && writes && <Both clash={clash} onChoose={(whose) => writing.choose(whose)} />}
      <div id="doc" ref={place} />
      {writes && (
        <p id={help} className="unseen">
          Escape and then Tab leaves the text. Alt and Enter opens the menu of a part, or the value or the link where you are. Control or Command and Enter ticks a to-do, and opens or closes a part in whose title you are.
        </p>
      )}
      {/* Beside the page and not in it: else the page counts as touched while the mouse is on a menu. */}
      {editor &&
        writes &&
        createPortal(
          <>
            <Asking editor={editor} first={first} onMake={onMake} say={say} />
            <Bubble editor={editor} onAsk={onAsk} />
            {asked && <Leading asked={asked} onGo={onGo} onClose={() => { setAsked(undefined); editor.view.focus(); }} />}
            <Grip editor={editor} opens={opens} onOpened={() => setOpens(undefined)} say={say} />
          </>,
          document.body,
        )}
    </>
  );
}
