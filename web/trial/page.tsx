import { Editor, type JSONContent } from "@tiptap/core";
import { history, redo, undo } from "@tiptap/pm/history";
import { keymap } from "@tiptap/pm/keymap";
import { Fragment, Slice, type Node as Part } from "@tiptap/pm/model";
import { liftListItem, sinkListItem, splitListItem } from "@tiptap/pm/schema-list";
import { TextSelection } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";
import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";

import { SCHEMA } from "./schema.ts";
import "./trial.css";

/** Our own form on the clipboard. Only a page of ours writes it. */
const OURS = "application/x-factkeep-parts";

/** What the server takes for each part: its number if nobody touched it, or what stands there now. */
type Left = { same: number } | { was?: number; node: JSONContent };

const children = (of: Part): Part[] => of.content.content.slice();

/** Finds each part of the page that was opened. Undoing makes new objects, so they are compared by what they say. */
function left(opened: Part, now: Part): Left[] {
  const [old, all] = [children(opened), children(now)];
  const is = (one: Part | undefined, other: Part | undefined) => !!one && !!other && (one === other || one.eq(other));
  const found: (number | undefined)[] = all.map(() => undefined);
  let first = 0;
  while (first < all.length && is(old[first], all[first])) found[first] = first++;
  let last = 0;
  while (last < Math.min(all.length, old.length) - first && is(old[old.length - 1 - last], all[all.length - 1 - last])) {
    found[all.length - 1 - last] = old.length - 1 - last;
    last++;
  }
  const free = new Set(old.keys());
  for (const at of found) if (at !== undefined) free.delete(at);
  all.forEach((part, at) => {
    if (found[at] !== undefined) return;
    const same = [...free].find((number) => is(old[number], part));
    if (same === undefined) return;
    found[at] = same;
    free.delete(same);
  });
  return all.map((part, at) => {
    const same = found[at];
    if (same !== undefined) return { same };
    const was = at > 0 ? (found[at - 1] ?? -2) + 1 : 0;
    return { ...(free.has(was) ? { was } : {}), node: part.toJSON() as JSONContent };
  });
}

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
  const lines = words.split(/\n+/).filter(Boolean);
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
  useEffect(() => {
    if (!place.current) return;
    const element = place.current;
    let editor = open(element, FIRST, setNote);
    let opened = editor.state.doc;
    // Only the test of the trial asks for these.
    Object.assign(window, {
      trial: {
        open: (content: JSONContent) => {
          editor.destroy();
          editor = open(element, content, setNote);
          opened = editor.state.doc;
        },
        left: () => left(opened, editor.state.doc),
        all: () => children(editor.state.doc).map((part) => part.toJSON()),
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
      <button type="button" id="after">
        Ask a question
      </button>
    </>
  );
}

const main = document.getElementById("main");
if (main) createRoot(main).render(<Page />);
