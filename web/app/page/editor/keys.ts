import { baseKeymap, chainCommands, exitCode, toggleMark } from "@tiptap/pm/commands";
import { closeHistory, history, redo, undo } from "@tiptap/pm/history";
import { keymap } from "@tiptap/pm/keymap";
import { liftListItem, sinkListItem, splitListItem } from "@tiptap/pm/schema-list";
import { AllSelection, Plugin, PluginKey, Selection, TextSelection, type Command, type EditorState, type Transaction } from "@tiptap/pm/state";

import { cellBelow, cellBeside, emptyCells, evenRows, fromTitle, holder, kindOf, lineBreak, move, placeOf, tick, turnInto, type Kind } from "./acts.ts";
import { lineOf } from "./lines.ts";
import { notes } from "./notes.ts";
import { flip, opened } from "./opened.ts";
import { schema, unseenIn } from "./schema.ts";
import { shownIn } from "./tabs.ts";
import { typed } from "./typed.ts";

const ITEM = schema.nodes["listItem"]!;
const look = (name: string): Command => toggleMark(schema.marks[name]!);

/** The next item of a list, or the end of the list if this one is empty. A new to-do is not done. */
const nextItem: Command = (state, dispatch) => {
  const item = holder(state.selection.$from);
  if (item?.node.type.name !== "listItem" || state.selection.$from.parent.type.name !== "paragraph") return false;
  if (!item.node.textContent && item.node.childCount === 1 && !item.node.firstChild?.childCount) return liftListItem(ITEM)(state, dispatch);
  return splitListItem(ITEM, { done: item.node.attrs["done"] === null ? null : false })(state, dispatch);
};

/** At the beginning of a part, the key takes first away what the part is, and only then the part. */
const plainer: Command = (state, dispatch) => {
  const { $from, empty } = state.selection;
  if (!empty || $from.parentOffset > 0) return false;
  const kind = kindOf(state);
  if (!kind || kind === "text") return false;
  const box = holder($from);
  // The second paragraph of an item or a box joins the first one.
  if (box && $from.index(box.depth) > 0) return false;
  return turnInto(kind)(state, dispatch);
};

const turn = (kind: Kind): Command => (state, dispatch) => (kindOf(state) === kind ? true : turnInto(kind)(state, dispatch));

/** Opens the part with this title, or closes it. */
const flipHere: Command = (state, dispatch) => {
  const { $from } = state.selection;
  return $from.parent.type.name === "boxTitle" && flip($from.before(-1), true)(state, dispatch);
};

/** All of the text, and not the properties and the title, which nobody sees here. */
const chooseAll: Command = (state, dispatch) => {
  dispatch?.(state.tr.setSelection(textOnly(state) ?? new AllSelection(state.doc)));
  return true;
};
const sizeOfUnseen = (doc: EditorState["doc"]): number => Array.from({ length: unseenIn(doc) }, (_, at) => doc.child(at).nodeSize).reduce((sum, size) => sum + size, 0);
/** The same choice without these, or nothing if it has none of them. */
export function textOnly(state: EditorState): TextSelection | undefined {
  const { doc, selection } = state;
  const isAll = selection.$from.depth > 0 || selection instanceof AllSelection || selection.from === 0;
  return unseenIn(doc) && isAll ? (TextSelection.between(doc.resolve(sizeOfUnseen(doc)), doc.resolve(doc.content.size)) as TextSelection) : undefined;
}
/** Puts the cursor at the first words of the text. Else a text that begins with a part that has none, such as a hidden note,
 * has that one chosen, and the first key would take it away. Below a heading that waits for words it is the line there. */
export function atWords(state: EditorState): Transaction {
  const { doc, tr } = state;
  const { from } = shownIn(state);
  const first = Selection.findFrom(doc.resolve(placeOf(doc, lineOf(doc, from) ? from + 1 : from)), 1, true);
  return first ? tr.setSelection(first) : tr;
}
/** Before the first part there is nothing that a person could take away. */
const isFirst: Command = (state) => {
  const { $from, empty } = state.selection;
  const before = unseenIn(state.doc);
  return before > 0 && empty && $from.pos === $from.start() && $from.index(0) === before && $from.depth === 1;
};

/** The keys of a text. The menu for blocks takes its own before these. */
export const KEYS: Record<string, Command> = {
  ...baseKeymap,
  Enter: chainCommands(cellBelow, fromTitle, nextItem, baseKeymap["Enter"]!),
  "Shift-Enter": chainCommands(lineBreak, baseKeymap["Enter"]!),
  "Mod-Enter": chainCommands(flipHere, tick, exitCode, cellBelow),
  Backspace: chainCommands(emptyCells, plainer, isFirst, baseKeymap["Backspace"]!),
  Delete: chainCommands(emptyCells, baseKeymap["Delete"]!),
  Tab: chainCommands(cellBeside(1), sinkListItem(ITEM)),
  "Shift-Tab": chainCommands(cellBeside(-1), liftListItem(ITEM)),
  "Alt-Shift-ArrowUp": move(-1),
  "Alt-Shift-ArrowDown": move(1),
  "Mod-a": chooseAll,
  "Mod-b": look("bold"),
  "Mod-i": look("italic"),
  "Mod-e": look("code"),
  "Mod-Shift-s": look("strike"),
  "Mod-Alt-0": turn("text"),
  "Mod-Alt-1": turn("h1"),
  "Mod-Alt-2": turn("h2"),
  "Mod-Alt-3": turn("h3"),
  "Mod-z": undo,
  "Mod-Shift-z": redo,
  "Mod-y": redo,
};

/** Whether the next Tab leaves the text. Escape says so, and every other key takes it back. */
const LEAVING = new PluginKey<boolean>("leaving");

/** After Escape, Tab is the key of the browser again and goes on to what stands beside the text. */
const leaving = new Plugin<boolean>({
  key: LEAVING,
  state: { init: () => false, apply: (tr, was) => (tr.getMeta(LEAVING) as boolean | undefined) ?? was },
  props: {
    handleKeyDown(view, event) {
      const leaves = LEAVING.getState(view.state) === true;
      if (event.key === "Escape") {
        view.dispatch(view.state.tr.setMeta(LEAVING, true));
        return true;
      }
      if (!leaves || event.key === "Shift") return false;
      if (event.key === "Tab") {
        // Nobody else may take this key, and the browser still gets it.
        event.stopImmediatePropagation();
        return false;
      }
      view.dispatch(view.state.tr.setMeta(LEAVING, false));
      return false;
    },
    handleDOMEvents: {
      blur(view) {
        if (LEAVING.getState(view.state)) view.dispatch(view.state.tr.setMeta(LEAVING, false));
        return false;
      },
    },
  },
});
export const isLeaving = (state: Parameters<typeof kindOf>[0]): boolean => LEAVING.getState(state) === true;

const unlessLeaving = (act: Command): Command => (state, dispatch, view) => !isLeaving(state) && act(state, dispatch, view);

/** Signs become a part after the last one stands there. So one undo gives the signs back. */
const signs = new Plugin({
  props: {
    handleTextInput(view, from, to, words) {
      if (view.composing) return false;
      if (emptyCells(view.state, view.dispatch)) {
        view.dispatch(view.state.tr.insertText(words));
        return true;
      }
      const now = view.state.apply(view.state.tr.insertText(words, from, to));
      if (!typed(now)) return false;
      view.dispatch(view.state.tr.insertText(words, from, to));
      const made = typed(view.state);
      if (made) view.dispatch(closeHistory(made).scrollIntoView());
      return true;
    },
  },
});

/** The server writes every row of a table with as many cells. */
export const even = new Plugin({
  appendTransaction: (all, before, now) => (all.some(({ docChanged }) => docChanged) ? evenRows(before.doc, now) : null),
});

/** Marks what others wrote, so that nobody takes it for a key of this person. */
export const LAID = "laid";

/** Nothing that a person does in the text may touch the properties or the title: they would not see it. */
export const guard = new Plugin({
  filterTransaction: (tr, state) => {
    if (!tr.docChanged || tr.getMeta(LAID) === true) return true;
    const before = unseenIn(state.doc);
    return unseenIn(tr.doc) === before && Array.from({ length: before }, (_, at) => at).every((at) => tr.doc.child(at).eq(state.doc.child(at)));
  },
});

/** What takes a key before the text does, such as an open menu. Whoever is open sets it. */
export type First = { current: ((event: KeyboardEvent) => boolean) | undefined };
const before = (first: First): Plugin => new Plugin({ props: { handleKeyDown: (_, event) => !event.isComposing && (first.current?.(event) ?? false) } });

/** All that answers to keys, in the order in which it is asked. */
export const plugins = (first: First, opensAll: () => boolean = () => false): Plugin[] => [
  before(first),
  opened(opensAll),
  notes(opensAll),
  leaving,
  signs,
  even,
  guard,
  keymap({ ...KEYS, Tab: unlessLeaving(KEYS["Tab"]!), "Shift-Tab": unlessLeaving(KEYS["Shift-Tab"]!) }),
  history(),
];
