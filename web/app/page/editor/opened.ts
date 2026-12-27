import type { Node as Part, ResolvedPos } from "@tiptap/pm/model";
import { Plugin, PluginKey, TextSelection, type Command, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

/** Each part that opens by its place, and whether it is open. This is only how one person looks at the page. */
type Seen = ReadonlyMap<number, boolean>;
const SEEN = new PluginKey<Seen>("opened");

type Told = { at: number; isOpen: boolean };
/** Says which parts are open from now on, by their places after this change. */
export const tellOpen = (tr: Transaction, all: readonly Told[]): Transaction => tr.setMeta(SEEN, all);

const byItself = (part: Part): boolean => part.attrs["fold"] === "open";

function look(doc: Part, known: (at: number, part: Part) => boolean): Map<number, boolean> {
  const all = new Map<number, boolean>();
  doc.descendants((node, at) => {
    if (node.type.name === "toggle") all.set(at, known(at, node));
    return !node.isTextblock;
  });
  return all;
}

/** Opens all parts around a place that would be hidden otherwise. */
function show(all: Map<number, boolean>, $at: ResolvedPos): void {
  for (let depth = $at.depth; depth > 0; depth--) if ($at.node(depth).type.name === "toggle" && $at.index(depth) > 0) all.set($at.before(depth), true);
}

/** Keeps which parts are open. With `opensAll` they are all open at first: nobody may be asked about words that they do not
 * see. The cursor is never in something that is hidden. */
export const opened = (opensAll: () => boolean): Plugin<Seen> =>
  new Plugin<Seen>({
    key: SEEN,
    state: {
      init: (_, { doc }) => look(doc, (_, part) => opensAll() || byItself(part)),
      apply(tr, was, _, now) {
        const said = tr.getMeta(SEEN) as readonly Told[] | undefined;
        if (!said && !tr.docChanged && !tr.selectionSet) return was;
        const kept = new Map<number, boolean>();
        for (const [at, isOpen] of was) {
          const { pos, deletedAfter } = tr.mapping.mapResult(at, 1);
          if (!deletedAfter) kept.set(pos, isOpen);
        }
        const all = tr.docChanged ? look(tr.doc, (at, part) => kept.get(at) ?? (opensAll() || byItself(part))) : kept;
        for (const { at, isOpen } of said ?? []) all.set(at, isOpen);
        show(all, now.selection.$from);
        show(all, now.selection.$to);
        return all;
      },
    },
    props: {
      decorations(state) {
        const open = [...(SEEN.getState(state) ?? [])].filter(([, isOpen]) => isOpen);
        return DecorationSet.create(state.doc, open.map(([at]) => Decoration.node(at, at + state.doc.nodeAt(at)!.nodeSize, { class: "is-open" }, { isOpen: true })));
      },
    },
  });

export const isOpenAt = (state: EditorState, at: number): boolean => SEEN.getState(state)?.get(at) ?? false;

/** Opens the part at this place, or closes it. With `writes` an empty one gets a line to write in. No page changes by that:
 * the server keeps no empty line. */
export const flip =
  (at: number, writes = false): Command =>
  (state, dispatch) => {
    const part = state.doc.nodeAt(at);
    if (part?.type.name !== "toggle") return false;
    const { tr, selection } = state;
    const opens = !isOpenAt(state, at);
    const title = at + 1 + part.firstChild!.nodeSize;
    tellOpen(tr, [{ at, isOpen: opens }]);
    if (opens && writes && part.childCount === 1) {
      tr.insert(title, state.schema.nodes["paragraph"]!.create());
      tr.setSelection(TextSelection.create(tr.doc, title + 1));
    } else if (!opens && selection.to > title && selection.from < at + part.nodeSize) tr.setSelection(TextSelection.create(tr.doc, title - 1));
    dispatch?.(tr);
    return true;
  };
