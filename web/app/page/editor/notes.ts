import type { Node as Part } from "@tiptap/pm/model";
import { NodeSelection, Plugin, PluginKey, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

import { isNote } from "../../../client/plain.ts";
import { tellOpen } from "./opened.ts";

/** What this person chose. Before that, the notes are shown to whoever is asked for a yes, and to nobody else. */
type Known = { chosen: boolean | undefined; opensAll: () => boolean };
const NOTES = new PluginKey<Known>("notes");

/** Where the notes stand that only agents read. */
export function notesIn(doc: Part): number[] {
  const all: number[] = [];
  doc.descendants((node, at) => {
    if ((node.type.name === "asIs" || node.type.name === "asIsWords") && isNote(String(node.attrs["text"]))) all.push(at);
    return true;
  });
  return all;
}

export function areShown(state: EditorState): boolean {
  const known = NOTES.getState(state);
  return known?.chosen ?? known?.opensAll() ?? false;
}

/** One that is chosen is seen, so that nobody takes away what they do not see. */
export const drawnIn = (state: EditorState, at: number): "shown" | "hidden" => (areShown(state) || (state.selection instanceof NodeSelection && state.selection.from === at) ? "shown" : "hidden");

/** Shows them where they stand, also in parts that are closed, or hides them. The text stays as it is. */
export function showNotes(state: EditorState, isShown: boolean): Transaction {
  const tr = state.tr.setMeta(NOTES, isShown);
  if (!isShown) return tr;
  const around = new Set<number>();
  for (const at of notesIn(state.doc)) {
    const $at = state.doc.resolve(at);
    for (let depth = $at.depth; depth > 0; depth--) if ($at.node(depth).type.name === "toggle") around.add($at.before(depth));
  }
  return tellOpen(tr, [...around].map((at) => ({ at, isOpen: true })));
}

export const notes = (opensAll: () => boolean): Plugin<Known> =>
  new Plugin<Known>({
    key: NOTES,
    state: {
      init: () => ({ chosen: undefined, opensAll }),
      apply(tr, was) {
        const said = tr.getMeta(NOTES) as boolean | undefined;
        return said === undefined ? was : { ...was, chosen: said };
      },
    },
    props: {
      decorations: (state) => DecorationSet.create(state.doc, notesIn(state.doc).filter((at) => drawnIn(state, at) === "hidden").map((at) => Decoration.node(at, at + state.doc.nodeAt(at)!.nodeSize, { hidden: "" }))),
    },
  });
