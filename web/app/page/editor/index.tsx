import { Editor, type NodeViewRenderer } from "@tiptap/core";
import { useEffect, useId, useReducer, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { Asking, type Make } from "./asking.tsx";
import { Both } from "./both.tsx";
import { Bubble } from "./bubble.tsx";
import { Grip } from "./grip.tsx";
import { LAID, plugins, type First } from "./keys.ts";
import { came } from "./came.ts";
import { drawn, itemView, toggleView } from "./looks.ts";
import { useTold } from "./open.ts";
import { pasting } from "./pasting.ts";
import { PARTS, schema } from "./schema.ts";
import type { Writing } from "./writing.ts";

export { storedAs, useTold, writingOf } from "./open.ts";
export type { Writing } from "./writing.ts";

const VIEWS: Record<string, NodeViewRenderer> = { listItem: itemView, toggle: toggleView };
const DRAWN = PARTS.map((part) => {
  const view = VIEWS[part.name];
  return view ? part.extend({ addNodeView: () => view }) : part;
});

/** The text of a page, to read and to write in. The elements and classes are those of the approved design, so that its
 * styles fit. `writingOf` makes the `writing`, which saves by itself, and says with `useTold` how far it is. `say` gets a line
 * for the person, such as after pasting. `onMake` makes a page below this one, and `onOpen` opens the page that a link such
 * as `[[Name]]` means. With `opensAll` no part is closed at first, such as while someone is asked for a yes. */
export function PageText({ writing, writes, say, onMake, onOpen, onAsk, opensAll = false }: { writing: Writing; writes: boolean; say: (words: string) => void; onMake: Make; onOpen: (link: string) => void; onAsk?: (words: string) => void; opensAll?: boolean }) {
  const { clash } = useTold(writing);
  const speak = useRef(say);
  const opener = useRef(onOpen);
  const isAll = useRef(opensAll);
  useEffect(() => {
    speak.current = say;
    opener.current = onOpen;
    isAll.current = opensAll;
  });
  const place = useRef<HTMLDivElement>(null);
  const first = useRef<First>({ current: undefined }).current;
  const [editor, setEditor] = useState<Editor>();
  const [opens, setOpens] = useState<number>();
  const [, draw] = useReducer((count: number) => count + 1, 0);
  const help = useId();
  useEffect(() => {
    if (!place.current) return;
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
        handleClickOn(_, __, node, ___, event) {
          if (node.type.name !== "mention" || event.button) return false;
          opener.current(String(node.attrs["text"]));
          return true;
        },
        handleKeyDown(view, event) {
          if (event.key !== "Enter" || !event.altKey) return false;
          setOpens(view.state.selection.$from.index(0));
          return true;
        },
      },
    });
    made.registerPlugin(drawn(() => made.isEditable));
    made.registerPlugin(came);
    for (const plugin of plugins(first, () => isAll.current)) made.registerPlugin(plugin);
    made.registerPlugin(pasting((words) => speak.current(words)));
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
  return (
    <>
      {clash && writes && <Both clash={clash} onChoose={(whose) => writing.choose(whose)} />}
      <div id="doc" ref={place} />
      {writes && (
        <p id={help} className="unseen">
          Escape and then Tab leaves the text. Alt and Enter opens the menu of a part. Control or Command and Enter ticks a to-do, and opens or closes a part in whose title you are.
        </p>
      )}
      {/* Beside the page and not in it: else the page counts as touched while the mouse is on a menu. */}
      {editor &&
        writes &&
        createPortal(
          <>
            <Asking editor={editor} first={first} onMake={onMake} say={say} />
            <Bubble editor={editor} onAsk={onAsk} />
            <Grip editor={editor} opens={opens} onOpened={() => setOpens(undefined)} />
          </>,
          document.body,
        )}
    </>
  );
}
