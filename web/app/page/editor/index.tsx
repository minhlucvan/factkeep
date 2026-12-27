import { Editor, type JSONContent } from "@tiptap/core";
import { useEffect, useId, useReducer, useRef, useState } from "react";
import { createPortal } from "react-dom";

import { Bubble } from "./bubble.tsx";
import { Grip } from "./grip.tsx";
import { plugins, type First } from "./keys.ts";
import { drawn, itemView } from "./looks.ts";
import { PARTS } from "./schema.ts";
import { SlashMenu } from "./slash-menu.tsx";

const DRAWN = PARTS.map((part) => (part.name === "listItem" ? part.extend({ addNodeView: () => itemView }) : part));

/** The text of a page, to read and to write in. The elements and classes are those of the approved design, so that its
 * styles fit. Nothing is saved here yet, and nothing can be pasted: that comes with the result of task 0.6. */
export function PageText({ doc, writes, onAsk }: { doc: JSONContent; writes: boolean; onAsk?: (words: string) => void }) {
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
      content: doc,
      editable: writes,
      extensions: DRAWN,
      injectCSS: false,
      enableInputRules: false,
      enablePasteRules: false,
      enableCoreExtensions: { keymap: false },
      editorProps: {
        attributes: { "aria-label": "Text of the page", "aria-describedby": help, ...(writes ? { role: "textbox", "aria-multiline": "true" } : { role: "document" }) },
        handleKeyDown(view, event) {
          if (event.key !== "Enter" || !event.altKey) return false;
          setOpens(view.state.selection.$from.index(0));
          return true;
        },
      },
    });
    made.registerPlugin(drawn(() => made.isEditable));
    for (const plugin of plugins(first)) made.registerPlugin(plugin);
    made.on("transaction", draw);
    // The keyboard is on its way to something else, and the bar asks where it went.
    made.on("focus", () => setTimeout(draw));
    made.on("blur", () => setTimeout(draw));
    setEditor(made);
    return () => {
      setEditor(undefined);
      made.destroy();
    };
  }, [doc, writes]);
  return (
    <>
      <div id="doc" ref={place} />
      {writes && (
        <p id={help} className="unseen">
          Escape and then Tab leaves the text. Alt and Enter opens the menu of a part.
        </p>
      )}
      {/* Beside the page and not in it: else the page counts as touched while the mouse is on a menu. */}
      {editor &&
        writes &&
        createPortal(
          <>
            <SlashMenu editor={editor} first={first} />
            <Bubble editor={editor} onAsk={onAsk} />
            <Grip editor={editor} opens={opens} onOpened={() => setOpens(undefined)} />
          </>,
          document.body,
        )}
    </>
  );
}
