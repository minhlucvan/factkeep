import { Editor, type JSONContent } from "@tiptap/core";
import { history, redo, undo } from "@tiptap/pm/history";
import { keymap } from "@tiptap/pm/keymap";
import { Fragment, Slice } from "@tiptap/pm/model";
import { liftListItem, sinkListItem, splitListItem } from "@tiptap/pm/schema-list";
import { TextSelection } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";
import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import { cellsOf } from "./page-cells.ts";
import type { Left } from "./page-follow.ts";
import { children, Sharing, type Stored, type Waits } from "./page-sharing.ts";
import { SCHEMA } from "./schema.ts";
import "./trial.css";

/** Our own form on the clipboard. Only a page of ours writes it. */
const OURS = "application/x-factkeep-parts";

/** Words of others stay words: no HTML of the clipboard is ever read. */
function put(view: EditorView, data: DataTransfer): "whole" | "words" | "nothing" {
  const { schema, tr } = view.state;
  const ours = data.getData(OURS);
  if (ours) {
    try {
      const slice = Slice.fromJSON(schema, JSON.parse(ours));
      slice.content.forEach((part) => part.check());
      view.dispatch(tr.replaceSelection(slice).scrollIntoView());
      return "whole";
    } catch {
      // Not in a form that we know. The words are taken below.
    }
  }
  const words = data.getData("text/plain").replace(/\r\n?/g, "\n");
  if (!words) return "nothing";
  if (view.state.selection.$from.parent.type.spec.code) {
    view.dispatch(tr.insertText(words).scrollIntoView());
    return "words";
  }
  const paragraph = schema.nodes["paragraph"]!;
  const cells = cellsOf(words);
  if (cells) {
    tr.deleteSelection();
    const { $from } = tr.selection;
    const inTable = Array.from({ length: $from.depth }, (_, depth) => $from.node(depth + 1)).some(({ type }) => type.name === "table");
    if (!inTable) {
      const row = (of: string[], kind: string) => schema.nodes["tableRow"]!.create(null, of.map((cell) => schema.nodes[kind]!.create(null, paragraph.create(null, cell ? schema.text(cell) : null))));
      const table = schema.nodes["table"]!.create(null, cells.map((of, at) => row(of, at === 0 ? "tableHeader" : "tableCell")));
      // Only a paragraph is parted for a table. It stands behind a list or a quotation, and not in it.
      if ($from.depth === 1 && $from.parent.type === paragraph) tr.replaceRangeWith($from.pos, $from.pos, table);
      else tr.insert($from.depth ? $from.after(1) : $from.pos, table);
      view.dispatch(tr.scrollIntoView());
      return "whole";
    }
  }
  // Only code keeps a tab. Elsewhere it would look different before and after saving.
  const lines = words.replace(/\t+/g, " ").split(/\n+/).filter(Boolean);
  const parts = lines.map((line) => paragraph.create(null, schema.text(line)));
  view.dispatch(tr.replaceSelection(new Slice(Fragment.from(parts), 1, 1)).scrollIntoView());
  return data.types.includes("text/html") ? "words" : "whole";
}

function open(element: HTMLElement, content: JSONContent, say: (words: string) => void): Editor {
  let mayLeave = false;
  const keep = (view: EditorView, event: ClipboardEvent) => {
    const { from, to, empty } = view.state.selection;
    if (empty || !event.clipboardData) return false;
    event.preventDefault();
    event.clipboardData.setData("text/plain", view.state.doc.textBetween(from, to, "\n\n"));
    event.clipboardData.setData(OURS, JSON.stringify(view.state.selection.content().toJSON()));
    if (event.type === "cut") view.dispatch(view.state.tr.deleteSelection().scrollIntoView());
    return true;
  };
  const take = (view: EditorView, event: Event, data: DataTransfer | null) => {
    event.preventDefault();
    if (data && put(view, data) === "words") say("The form was left out. The words are here.");
    return true;
  };
  const editor = new Editor({
    element,
    content,
    extensions: SCHEMA,
    injectCSS: false,
    enableInputRules: false,
    enablePasteRules: false,
    editorProps: {
      attributes: {
        class: "text",
        role: "textbox",
        "aria-multiline": "true",
        "aria-label": "Text of the page",
        "aria-describedby": "help",
      },
      // These come before ProseMirror reads the clipboard, which our rules would refuse.
      handleDOMEvents: {
        copy: keep,
        cut: keep,
        paste: (view, event) => take(view, event, event.clipboardData),
        drop: (view, event) => (view.dragging ? false : take(view, event, event.dataTransfer)),
      },
      handleKeyDown: (_view, event) => {
        if (event.key === "Escape") return (mayLeave = true);
        // The browser takes this Tab, and goes on to what stands below the text.
        if (event.key === "Tab" && mayLeave) return !(event.stopPropagation(), true);
        if (event.key !== "Shift") mayLeave = false;
        return false;
      },
    },
  });
  const item = editor.schema.nodes["listItem"]!;
  const unlessLeaving = (command: ReturnType<typeof sinkListItem>): typeof command => (state, dispatch) =>
    !mayLeave && command(state, dispatch);
  editor.registerPlugin(history());
  editor.registerPlugin(
    keymap({
      "Mod-z": undo,
      "Mod-Shift-z": redo,
      Enter: splitListItem(item),
      Tab: unlessLeaving(sinkListItem(item)),
      "Shift-Tab": unlessLeaving(liftListItem(item)),
    }),
    (mine, others) => [mine, ...others],
  );
  return editor;
}

const FIRST: JSONContent = {
  type: "doc",
  content: [
    { type: "heading", attrs: { level: 2 }, content: [{ type: "text", text: "Opening the shop" }] },
    { type: "paragraph", content: [{ type: "text", text: "The first person in turns on the ovens." }] },
    {
      type: "bulletList",
      content: ["Milk", "Bread"].map((text) => ({
        type: "listItem",
        attrs: { done: null },
        content: [{ type: "paragraph", content: [{ type: "text", text }] }],
      })),
    },
  ],
};

function Page() {
  const place = useRef<HTMLDivElement>(null);
  const [note, setNote] = useState("");
  const [waits, setWaits] = useState<Waits>({ offer: false, clash: false });
  const page = useRef<Sharing>(undefined);
  useEffect(() => {
    if (!place.current) return;
    const element = place.current;
    // The test stands for the server: it sees what is asked, and answers when it wants to.
    let asked: { saw: number; left: Left[]; answer: (page: Stored) => void } | null = null;
    const ask = (saw: number, left: Left[]) =>
      new Promise<Stored>((answer) => {
        asked = { saw, left, answer };
      });
    const begin = (stored: Stored) => {
      const made = open(element, stored.doc, setNote);
      const parts = made.schema.nodeFromJSON(stored.doc);
      return { editor: made, opened: parts, sharing: (page.current = new Sharing(made, stored, ask, setWaits)) };
    };
    let { editor, opened, sharing } = begin({ version: 1, doc: FIRST });
    // Only the test of the trial asks for these.
    Object.assign(window, {
      trial: {
        open: (doc: JSONContent) => {
          editor.destroy();
          asked = null;
          ({ editor, opened, sharing } = begin({ version: 1, doc }));
        },
        left: () => sharing.look().left,
        all: () => children(editor.state.doc).map((part) => part.toJSON()),
        save: () => sharing.save(),
        asked: () => asked && { saw: asked.saw, left: asked.left },
        answer: (page: Stored) => {
          asked?.answer(page);
          asked = null;
        },
        heard: (page: Stored) => sharing.heard(page),
        isComposing: () => editor.view.composing,
        words: () => editor.state.doc.textBetween(0, editor.state.doc.content.size, "\n", "\n"),
        /** Puts the cursor behind the first letter of a part. `false` if nobody can write there. */
        goTo: (number: number) => {
          const part = opened.child(number);
          let at = -1;
          let start = 0;
          for (let before = 0; before < number; before++) start += opened.child(before).nodeSize;
          part.descendants((inner, place) => {
            if (at < 0 && inner.isText) at = start + 1 + place + 1;
            return at < 0;
          });
          if (at < 0) return false;
          editor.view.focus();
          editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(editor.state.doc, at)));
          return true;
        },
        select: (from: number, to: number) => {
          editor.view.focus();
          editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(editor.state.doc, from, to)));
        },
      },
    });
    return () => editor.destroy();
  }, []);
  return (
    <>
      <label htmlFor="title">Title</label>
      <input id="title" defaultValue="Opening" />
      <p id="help">Escape and then Tab leaves the text.</p>
      <div ref={place} />
      <p id="note" role="status">
        {note}
      </p>
      {waits.offer && (
        <button type="button" id="offer" onClick={() => page.current?.show()}>
          Show what someone else changed
        </button>
      )}
      {waits.clash && (
        <p id="clash">
          Someone else changed the same part.{" "}
          <button type="button" id="mine" onClick={() => page.current?.choose("mine")}>
            Keep mine
          </button>{" "}
          <button type="button" id="theirs" onClick={() => page.current?.choose("theirs")}>
            Take theirs
          </button>
        </p>
      )}
      <button type="button" id="after">
        Ask a question
      </button>
    </>
  );
}

const main = document.getElementById("main");
if (main) createRoot(main).render(<Page />);
