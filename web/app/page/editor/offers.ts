import type { Editor } from "@tiptap/core";
import { Selection } from "@tiptap/pm/state";

import type { PartOf, Shows } from "../../folder/index.tsx";
import { putPart, takeOff } from "./adding.ts";
import { insert, placeOf, type BlockName } from "./acts.ts";
import type { Beyond, Offer } from "../../offers.ts";
export { listsOf, offersFor, viewsOf } from "../../offers.ts";
export type { Beyond, Offer } from "../../offers.ts";
import { anywhere, shownIn } from "./tabs.ts";

const NAMES: Record<Exclude<Shows, "view">, string> = { table: "All pages", tasks: "Tasks", pages: "Pages" };

/** Does what a person chose from these. `asked` are the words that stood there for it, such as `/tasks`. */
export function add(editor: Editor, one: Offer, asked: { from: number; to: number }, { onPage, onProperty, onFile, onTab, onAdded }: Beyond): void {
  const { state, view } = editor;
  const [act, show, kind = null] = one.id.split(" ");
  if (act === "put") {
    const part: PartOf = show === "view" ? { show, to: `/${kind}`, title: one.name, kind: null, view: null, whole: false } : { show: show as Shows, to: "#", title: kind === null ? NAMES[show as keyof typeof NAMES] : one.name, kind, view: null, whole: false };
    const before = new Set(partsIn(editor));
    putPart(part, asked)(state, view.dispatch);
    const mine = partsIn(editor).find((node) => !before.has(node));
    return onAdded(() => {
      let place: number | undefined;
      editor.state.doc.forEach((node, at) => void (node === mine && (place = at)));
      if (place !== undefined) takeOff(place)(editor.state, (tr) => view.dispatch(anywhere(tr)));
    });
  }
  if (act === "link") {
    // It goes on as if the person had typed this sign themself. In a word it would mean nothing.
    const $from = state.doc.resolve(asked.from);
    const isInWord = $from.depth > 0 && /\S$/.test($from.parent.textBetween(0, $from.parentOffset, "\n", "\ufffc"));
    const sign = state.schema.text(isInWord ? " @" : "@");
    const tr = state.tr.replaceWith(asked.from, asked.to, $from.depth ? sign : state.schema.nodes["paragraph"]!.create(null, sign));
    return void view.dispatch(tr.setSelection(Selection.near(tr.doc.resolve(tr.mapping.map(asked.to)), -1)).scrollIntoView());
  }
  const other = { file: onFile && (() => onFile(asked.from === asked.to)), page: onPage, property: onProperty, tab: onTab }[act ?? ""];
  if (!other) return void insert(one.id as BlockName, asked)(state, view.dispatch);
  if (asked.to > asked.from) view.dispatch(state.tr.delete(asked.from, asked.to));
  other();
}

const partsIn = ({ state }: Editor) => state.doc.content.content.filter(({ type }) => type.name === "part");

/** The end of what one sees, where "Add to this page" puts something. An empty last line is used for it. */
export function endOf({ state }: Editor): number {
  const { from, to } = shownIn(state);
  const last = to > from ? state.doc.child(to - 1) : undefined;
  const end = placeOf(state.doc, to);
  return last?.type.name === "paragraph" ? end - 1 : end;
}
