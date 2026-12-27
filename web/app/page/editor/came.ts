import { Plugin, PluginKey, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

/** So long one sees what someone else changed. */
export const MOMENT = 3_000;

/** `came`: these parts stand there since now. `goes`: the moment of the ones with this number is over. */
type Said = { came: readonly { from: number; to: number }[]; turn: number } | { goes: number };
const CAME = new PluginKey<DecorationSet>("came");

export const tellCame = (tr: Transaction, said: Said): Transaction => tr.setMeta(CAME, said);

/** Marks what someone else just changed, while this person writes on. */
export const came = new Plugin<DecorationSet>({
  key: CAME,
  state: {
    init: () => DecorationSet.empty,
    apply(tr, was) {
      const all = was.map(tr.mapping, tr.doc);
      const said = tr.getMeta(CAME) as Said | undefined;
      if (!said) return all;
      if ("goes" in said) return all.remove(all.find(undefined, undefined, ({ turn }) => turn === said.goes));
      return all.add(
        tr.doc,
        said.came.map(({ from, to }) => Decoration.node(from, to, { class: "came" }, { turn: said.turn })),
      );
    },
  },
  props: { decorations: (state) => CAME.getState(state) },
});

export const cameIn = (state: EditorState): { from: number; to: number }[] => (CAME.getState(state)?.find() ?? []).map(({ from, to }) => ({ from, to })).toSorted((one, two) => one.from - two.from);
