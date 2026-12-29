import type { Node as Part } from "@tiptap/pm/model";
import { closeHistory } from "@tiptap/pm/history";
import { Plugin, PluginKey, Selection, TextSelection, type Command, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

import { LAID } from "./keys.ts";
import { placeOf } from "./acts.ts";
import { unseenIn } from "./schema.ts";

/** The headings of the page that begin a tab, with their number among the parts of the page. */
export function tabsIn(doc: Part): { name: string; at: number }[] {
  const all: { name: string; at: number }[] = [];
  doc.forEach((node, _, at) => {
    if (node.type.name === "heading" && node.attrs["tab"]) all.push({ name: node.textContent.trim(), at });
  });
  return all;
}

/** The parts of the page that stand in a tab: from this number to before that one. The first tab has what stands before
 * the first heading. Each other one begins with its heading. */
export function sectionAt(doc: Part, tab: number): { from: number; to: number } {
  const starts = [0, ...tabsIn(doc).map(({ at }) => at), doc.childCount];
  const now = Math.min(tab, starts.length - 2);
  return { from: starts[now]!, to: starts[now + 1]! };
}
/** What one sees of it: the heading stands in the row of the tabs, and the properties and the title above the text. */
export function shownIn(state: EditorState): { from: number; to: number } {
  const now = nowIn(state);
  const { from, to } = sectionAt(state.doc, now);
  return { from: now ? from + 1 : unseenIn(state.doc), to };
}

type Own = { now: number };
const KEY = new PluginKey<Own>("tabs");
/** An act on the tabs themselves, which may move what nobody sees. */
const ACT = "tabs of the page";

/** The tab that is shown. `0` is the first one, which every page has. */
export const nowIn = (state: EditorState): number => KEY.getState(state)?.now ?? 0;

export const turnTo = (state: EditorState, now: number): Transaction => state.tr.setMeta(KEY, now).setMeta("addToHistory", false);

/** Whether this would change what stands in a tab that nobody sees. */
export function cutsUnseen(tr: Transaction, state: EditorState): boolean {
  const now = nowIn(state);
  const before = state.doc;
  const { from, to } = sectionAt(before, now);
  const above = now ? from + 1 : from;
  const below = before.childCount - to;
  const after = tr.doc;
  if (after.childCount < above + below) return true;
  const isSame = (one: Part, two: Part) => one === two || one.eq(two);
  for (let at = 0; at < above; at++) if (!isSame(before.child(at), after.child(at))) return true;
  for (let at = 1; at <= below; at++) if (!isSame(before.child(before.childCount - at), after.child(after.childCount - at))) return true;
  return false;
}

/** Where the shown tab is after a change, also if someone else put one before it. */
function afterwards(tr: Transaction, { now }: Own, before: Part): Own {
  const wanted = tr.getMeta(KEY) as number | undefined;
  const tabs = tabsIn(tr.doc);
  if (wanted !== undefined) return { now: Math.min(wanted, tabs.length) };
  if (!now || !tr.docChanged) return { now };
  const was = tabsIn(before)[now - 1];
  if (was) {
    const { pos, deleted } = tr.mapping.mapResult(placeOf(before, was.at));
    const found = tabs.findIndex(({ at }) => placeOf(tr.doc, at) === pos);
    if (!deleted && found >= 0) return { now: found + 1 };
    const named = tabs.findIndex(({ name }) => name === was.name);
    if (named >= 0) return { now: named + 1 };
  }
  return { now: Math.min(now, tabs.length) };
}

/** A tab without a part has no place for the cursor, and what a person types then would go nowhere. So it gets a line. That
 * alone is no change of the page: it is saved with the words that someone writes on it. */
function lineIn(state: EditorState): Transaction | null {
  if (!nowIn(state)) return null;
  const { from, to } = shownIn(state);
  if (from < to) return null;
  const place = placeOf(state.doc, from);
  const { tr } = state;
  tr.insert(place, state.schema.nodes["paragraph"]!.create());
  return tr.setSelection(TextSelection.create(tr.doc, place + 1)).setMeta(LAID, true);
}

/** Shows one tab, and keeps the others from every act of a person that is not about the tabs. */
export const only = (first: () => number = () => 0, writes: () => boolean = () => true): Plugin<Own> =>
  new Plugin<Own>({
    key: KEY,
    state: { init: (_, { doc }) => ({ now: Math.min(first(), tabsIn(doc).length) }), apply: (tr, own, { doc }) => afterwards(tr, own, doc) },
    filterTransaction: (tr, state) => !tr.docChanged || tr.getMeta(LAID) === true || tr.getMeta(ACT) === true || tr.getMeta("history$") !== undefined || !tabsIn(state.doc).length || !cutsUnseen(tr, state),
    appendTransaction: (_, __, state) => (writes() ? lineIn(state) : null),
    props: {
      decorations: (state) => {
        if (!tabsIn(state.doc).length) return DecorationSet.empty;
        const { from, to } = shownIn(state);
        const all: Decoration[] = [];
        state.doc.forEach((node, place, at) => {
          if (at < from || at >= to) all.push(Decoration.node(place, place + node.nodeSize, { class: "in-other-tab" }));
        });
        return DecorationSet.create(state.doc, all);
      },
    },
  });

/** This may change what stands in another tab, because the person asked for just that. */
export const anywhere = (tr: Transaction): Transaction => tr.setMeta(ACT, true);
const act = (tr: Transaction, now: number): Transaction => closeHistory(anywhere(tr.setMeta(KEY, now)));

/** Puts a new tab behind the others, with a line to write on. */
export const addTab =
  (name: string): Command =>
  ({ doc, tr, schema }, dispatch) => {
    const heading = schema.nodes["heading"]!.create({ level: 2, tab: true }, name ? schema.text(name) : undefined);
    const place = doc.content.size;
    tr.insert(place, [heading, schema.nodes["paragraph"]!.create()]);
    tr.setSelection(TextSelection.create(tr.doc, place + heading.nodeSize + 1));
    dispatch?.(act(tr, tabsIn(tr.doc).length).scrollIntoView());
    return true;
  };

const headingOf = (doc: Part, tab: number): { node: Part; at: number; place: number } | undefined => {
  const at = tabsIn(doc)[tab - 1]?.at;
  return at === undefined ? undefined : { node: doc.child(at), at, place: placeOf(doc, at) };
};

export const nameTab =
  (tab: number, name: string): Command =>
  (state, dispatch) => {
    const own = headingOf(state.doc, tab);
    if (!own) return false;
    const from = own.place + 1;
    const { tr } = state;
    if (name) tr.replaceWith(from, from + own.node.content.size, state.schema.text(name));
    else tr.delete(from, from + own.node.content.size);
    dispatch?.(act(tr, nowIn(state)));
    return true;
  };

/** Moves a tab with all its text before or behind the one beside it. */
export const moveTab =
  (tab: number, by: -1 | 1): Command =>
  ({ doc, tr }, dispatch) => {
    const other = tab + by;
    if (tab < 1 || other < 1 || Math.max(tab, other) > tabsIn(doc).length) return false;
    const [first, second] = [sectionAt(doc, Math.min(tab, other)), sectionAt(doc, Math.max(tab, other))];
    const [from, middle, to] = [placeOf(doc, first.from), placeOf(doc, second.from), placeOf(doc, second.to)];
    const moves = doc.slice(from, middle).content;
    tr.insert(to, moves).delete(from, middle);
    dispatch?.(act(tr, other));
    return true;
  };

/** Its heading is one like any other then, and its text belongs to the tab before it. So no word goes. */
export const takeTabAway =
  (tab: number): Command =>
  ({ doc, tr }, dispatch) => {
    const own = headingOf(doc, tab);
    if (!own) return false;
    if (own.node.content.size) tr.setNodeMarkup(own.place, undefined, { ...own.node.attrs, tab: null });
    else tr.delete(own.place, own.place + own.node.nodeSize);
    tr.setSelection(Selection.near(tr.doc.resolve(Math.min(own.place + 1, tr.doc.content.size))));
    dispatch?.(act(tr, tab - 1));
    return true;
  };

/** Chooses all that one sees. */
export const chooseTab: Command = (state, dispatch) => {
  if (!tabsIn(state.doc).length) return false;
  const { from, to } = shownIn(state);
  const [start, end] = [placeOf(state.doc, from), placeOf(state.doc, to)];
  if (start < end) dispatch?.(state.tr.setSelection(TextSelection.between(state.doc.resolve(start), state.doc.resolve(end))));
  return true;
};
