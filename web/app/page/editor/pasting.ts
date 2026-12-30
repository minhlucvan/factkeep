import { Fragment, Slice } from "@tiptap/pm/model";
import { Plugin, Selection, type EditorState, type Transaction } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";

import { isOurCopy, wasCopied } from "../../../client/copied.ts";
import { around } from "./acts.ts";
import { cellsOf } from "./cells.ts";
import { textOnly } from "./keys.ts";
import type { Given as Files } from "./putting.ts";
import { isLostIn, isUnseen, schema, seenIn, wordsOf } from "./schema.ts";

/** Our own form on the clipboard. Any other site can write it too. */
const OURS = "application/x-factkeep-parts";

/** What goes to another place, also in the same page. The properties and the title of one page are not those of another. */
function loose(slice: Slice): Slice {
  const parts = seenIn(slice.content).content;
  const seen = parts.filter((part) => !isUnseen(part));
  return new Slice(Fragment.from(seen), seen.length === parts.length ? slice.openStart : 0, slice.openEnd);
}

/** What a person reads who copies such a value. */
export const LOST = "Nobody can tell what some of these words say now. The copy has them as they were written.";

type Given = Pick<DataTransfer, "getData" | "types">;

/** What was chosen, for a page of ours and for everyone else. */
export function copied(state: EditorState): Record<string, string> {
  const slice = loose(state.selection.content());
  const ours = JSON.stringify(slice.toJSON());
  wasCopied(ours);
  return { "text/plain": slice.content.content.map(wordsOf).join("\n\n"), [OURS]: ours };
}

/** What the text becomes. Words of others stay words: no HTML of the clipboard is ever read. `isWhole` says that no form was
 * lost. */
export function pasted(state: EditorState, data: Given): { tr: Transaction; isWhole: boolean } | undefined {
  const { tr } = state;
  const inText = textOnly(state);
  if (inText && state.selection.from === 0) tr.setSelection(inText);
  const isCode = state.selection.$from.parent.type.spec.code === true;
  // From anywhere else only the words come in: a note for agents could be among the parts, and nobody would see it.
  const ours = isCode ? "" : data.getData(OURS);
  if (isOurCopy(ours)) {
    try {
      const slice = loose(Slice.fromJSON(schema, JSON.parse(ours)));
      slice.content.forEach((part) => part.check());
      if (slice.size) return { tr: tr.replaceSelection(slice), isWhole: true };
    } catch {
      // Not in a form that we know. The words are taken below.
    }
  }
  const words = data.getData("text/plain").replace(/\r\n?/g, "\n");
  if (!words) return undefined;
  const isWhole = !data.types.includes("text/html") && !ours;
  if (isCode) return { tr: tr.insertText(words), isWhole: true };
  const paragraph = schema.nodes["paragraph"]!;
  const cells = around(state.selection.$from, "table") ? undefined : cellsOf(words);
  if (cells) {
    const row = (of: string[], kind: string) => schema.nodes["tableRow"]!.create(null, of.map((cell) => schema.nodes[kind]!.create(null, paragraph.create(null, cell ? schema.text(cell) : null))));
    const table = schema.nodes["table"]!.create(null, cells.map((of, at) => row(of, at === 0 ? "tableHeader" : "tableCell")));
    tr.deleteSelection();
    const { $from } = tr.selection;
    // Only a paragraph is parted for a table. It stands behind a list or a quotation, and not in it.
    if ($from.depth === 1 && $from.parent.type === paragraph) tr.replaceRangeWith($from.pos, $from.pos, table);
    else tr.insert($from.depth ? $from.after(1) : $from.pos, table);
    return { tr, isWhole: true };
  }
  // Only code keeps a tab. Elsewhere it would look different before and after saving.
  const lines = words.replace(/\t+/g, " ").split(/\n+/).filter(Boolean);
  const parts = lines.map((line) => paragraph.create(null, schema.text(line)));
  return { tr: tr.replaceSelection(new Slice(Fragment.from(parts), 1, 1)), isWhole };
}

type Brought = Given & Partial<Pick<DataTransfer, "files" | "items">>;

/** The files in what is pasted or dropped. Nothing if words are meant: a program for tables puts a picture beside them. */
export function filesIn(data: Brought): Files | undefined {
  if (!data.files?.length || (data.getData("text/plain") && data.types.includes("text/html")) || data.getData(OURS)) return undefined;
  const all: { files: File[]; folders: string[] } = { files: [], folders: [] };
  for (const one of data.items ?? []) {
    const file = one.kind === "file" ? one.getAsFile() : null;
    if (!file) continue;
    // A folder comes as a file that nobody can read.
    if (one.webkitGetAsEntry()?.isDirectory) all.folders.push(file.name);
    else all.files.push(file);
  }
  return all;
}

/** The clipboard, before ProseMirror reads it: it would have the browser read the HTML, which our rules refuse. */
export const pasting = (say: (words: string) => void, onFiles: (files: Files) => void = () => undefined): Plugin => {
  const keep = (view: EditorView, event: ClipboardEvent) => {
    const { empty } = view.state.selection;
    if (empty || !event.clipboardData) return false;
    event.preventDefault();
    if (isLostIn(view.state.selection.content().content)) say(LOST);
    for (const [type, words] of Object.entries(copied(view.state))) event.clipboardData.setData(type, words);
    if (event.type === "cut" && view.editable) {
      const { tr, selection } = view.state;
      view.dispatch(tr.setSelection((selection.from === 0 && textOnly(view.state)) || selection).deleteSelection().scrollIntoView());
    }
    return true;
  };
  const take = (view: EditorView, event: Event, data: DataTransfer | null) => {
    event.preventDefault();
    const files = data && filesIn(data);
    if (files) {
      if (view.editable) onFiles(files);
      return true;
    }
    const made = view.editable && data ? pasted(view.state, data) : undefined;
    if (!made) return true;
    view.dispatch(made.tr.scrollIntoView());
    say(made.isWhole ? "" : "The form was left out. The words are here.");
    return true;
  };
  return new Plugin({
    props: {
      handleDOMEvents: {
        copy: keep,
        cut: keep,
        paste: (view, event) => take(view, event, event.clipboardData),
        drop(view, event) {
          if (view.dragging) {
            // With one of these keys it stays where it was too.
            if (event.altKey || event.ctrlKey) view.dragging = { ...view.dragging, slice: loose(view.dragging.slice) };
            return false;
          }
          const at = view.posAtCoords({ left: event.clientX, top: event.clientY });
          if (at && view.editable) {
            const { doc, tr } = view.state;
            view.dispatch(tr.setSelection(Selection.near(doc.resolve(at.pos))));
          }
          return take(view, event, event.dataTransfer);
        },
      },
    },
  });
};
