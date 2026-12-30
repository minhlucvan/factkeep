import type { Editor } from "@tiptap/core";
import { Selection } from "@tiptap/pm/state";

import type { SignName } from "../../../design/signs.tsx";
import type { KindList } from "../../../client/shapes.ts";
import type { ViewLine } from "../../../client/views.ts";
import type { PartOf, Shows } from "../../folder/index.tsx";
import { manyOf } from "../../words.ts";
import { putPart, takeOff } from "./adding.ts";
import { BLOCKS, insert, placeOf, type BlockName } from "./acts.ts";
import { anywhere, shownIn } from "./tabs.ts";

/** What else can be added to a page, beside a block of its text. */
export type Beyond = {
  /** Opens the window for a new page in this one. */
  onPage?: (() => void) | undefined;
  /** Opens a line for a new property. */
  onProperty?: (() => void) | undefined;
  /** Lets the person choose files: for the end of the page, or for where they write. */
  onFile?: ((isAtEnd: boolean) => void) | undefined;
  onTab: () => void;
  /** Says what was done, with the way back. */
  onAdded: (undo: () => void) => void;
};
export type Offer = { id: string; name: string; sign: SignName; says?: string; also?: string };

const HERE: readonly Offer[] = [
  { id: "put tasks", sign: "list", name: "Tasks", says: "Of this page and all below it", also: "to do" },
  { id: "list", sign: "table", name: "A list of …", says: "A table, a board or cards", also: "table board gallery collection database" },
  { id: "put pages", sign: "doc", name: "Pages in here", also: "list folder" },
];
const VIEW: Offer = { id: "view", sign: "gallery", name: "A view", says: "Numbers, tables and charts", also: "chart graph dashboard number calendar" };

/** All that "/" and "Add to this page" offer: what stands by itself first, and then the blocks. A view only if there is one. */
export const offersFor = ({ onPage, onProperty, onFile }: Pick<Beyond, "onPage" | "onProperty" | "onFile">, hasViews = false): readonly Offer[] => [
  ...HERE,
  ...(hasViews ? [VIEW] : []),
  { id: "link", sign: "link", name: "A link to a page", says: "Or type @ or [[ and its name", also: "mention page" },
  ...(onFile ? [{ id: "file", sign: "out" as const, name: "File", says: "From your computer", also: "upload pdf excel word picture image attachment" }] : []),
  ...(onPage ? [{ id: "page", sign: "plus" as const, name: "A new page inside" }] : []),
  ...(onProperty ? [{ id: "property", sign: "number" as const, name: "A property", also: "field value" }] : []),
  { id: "tab", sign: "window", name: "A tab", says: "A text of its own on this page" },
  ...BLOCKS,
];

/** What a list can show: all pages, or those of one kind. */
export const listsOf = (kinds: KindList["kinds"] = []): readonly Offer[] => [
  { id: "put table", sign: "doc", name: "All pages in here" },
  ...kinds.map(({ key, name }): Offer => ({ id: `put table ${key.split("/").at(-1)}`, sign: "table", name: manyOf(name) })),
];

/** The views that can stand on a page. One that nobody said yes to would show nothing to the others. */
export const viewsOf = (views: readonly ViewLine[] = []): readonly Offer[] => views.filter(({ approved, is_off }) => approved !== undefined && !is_off).map(({ view, title }) => ({ id: `put view ${view}`, sign: "gallery", name: title }));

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
