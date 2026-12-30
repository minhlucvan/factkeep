import { Fragment, NodeRange, type Node as Part, type NodeType, type ResolvedPos, type Schema } from "@tiptap/pm/model";
import { liftListItem, wrapInList } from "@tiptap/pm/schema-list";
import { EditorState, NodeSelection, Selection, TextSelection, type Command, type Transaction } from "@tiptap/pm/state";
import { StepMap } from "@tiptap/pm/transform";
import { lift, wrapIn } from "@tiptap/pm/commands";

import type { SignName } from "../../../design/signs.tsx";
import type { Color } from "../../../design/tile.tsx";
import { colored, NEW } from "./boxes.ts";
import { isOpenAt } from "./opened.ts";
import { isUnseen, leafWords, OUTSIDE, seenIn, unseenIn } from "./schema.ts";

/** What a part with words can be. */
export const KINDS = ["text", "h1", "h2", "h3", "bullets", "numbers", "todo", "toggle", "quote", "callout", "code"] as const;
export type Kind = (typeof KINDS)[number];
/** What can be put into a page. */
export type BlockName = Kind | "line" | "table";
/** `also` are other words that a person may look for. */
export type Block = { id: BlockName; sign: SignName; name: string; says?: string; also?: string };

export const BLOCKS: readonly Block[] = [
  { id: "text", sign: "text", name: "Text", says: "Plain words", also: "paragraph" },
  { id: "h1", sign: "h1", name: "Heading 1", says: "Large", also: "title" },
  { id: "h2", sign: "h2", name: "Heading 2", says: "Middle", also: "title" },
  { id: "h3", sign: "h3", name: "Heading 3", says: "Small", also: "title" },
  { id: "bullets", sign: "bullet", name: "Bullet list", also: "points" },
  { id: "numbers", sign: "ordered", name: "Numbered list", also: "ordered steps" },
  { id: "todo", sign: "tick", name: "To-do list", also: "checkbox tick task" },
  { id: "toggle", sign: "toggle", name: "Toggle", says: "Hides what is inside", also: "details open close" },
  { id: "quote", sign: "quote", name: "Quote", also: "citation" },
  { id: "callout", sign: "call", name: "Callout", says: "A box that stands out", also: "note tip warning" },
  { id: "code", sign: "code", name: "Code", also: "program" },
  { id: "line", sign: "line", name: "Line", says: "Separates two parts", also: "divider rule" },
  { id: "table", sign: "table", name: "Table", says: "A simple one, for words", also: "grid rows columns" },
];

const LISTS = ["bulletList", "orderedList"];
const type = (schema: Schema, name: string): NodeType => schema.nodes[name]!;

/** The innermost node around a place that is one of these, with its depth. */
export function around($at: ResolvedPos, ...names: string[]): { node: Part; depth: number } | undefined {
  for (let depth = $at.depth; depth > 0; depth--) if (names.includes($at.node(depth).type.name)) return { node: $at.node(depth), depth };
  return undefined;
}

/** The innermost part around a place that holds other parts. */
export const holder = ($at: ResolvedPos) => around($at, "listItem", "blockquote", "callout", "toggle");

/** What the part with the cursor is. Nothing for a table and for what stands as it is written. */
export function kindOf({ selection: { $from } }: EditorState): Kind | undefined {
  if (!$from.depth || around($from, "table")) return undefined;
  const { parent } = $from;
  if (parent.type.name === "codeBlock") return "code";
  if (parent.type.name === "heading") return `h${Math.min(Number(parent.attrs["level"]), 3)}` as Kind;
  const box = holder($from);
  const name = box?.node.type.name;
  // In a part that opens only the title is what turns. All else in it is as anywhere in the page.
  if (!box || (name === "toggle" && parent.type.name !== "boxTitle")) return "text";
  if (name === "toggle" || name === "callout") return name;
  if (name === "blockquote") return "quote";
  if (box.node.attrs["done"] !== null) return "todo";
  return $from.node(box.depth - 1).type.name === "orderedList" ? "numbers" : "bullets";
}

/** Several acts as one, so that one undo takes them back. */
class Several {
  #now: EditorState;
  readonly tr: Transaction;

  constructor(state: EditorState) {
    this.#now = state;
    this.tr = state.tr;
  }

  get now(): EditorState {
    return this.#now;
  }

  run(act: Command): boolean {
    return act(this.#now, (tr) => this.add(tr));
  }

  add(tr: Transaction): void {
    for (const step of tr.steps) this.tr.step(step);
    this.#now = this.#now.apply(tr);
  }

  select(from: number, to = from): void {
    const { tr } = this.#now;
    this.add(tr.setSelection(TextSelection.between(tr.doc.resolve(from), tr.doc.resolve(to))));
  }

  /** Where the cursor stands in the end. */
  end(selection = this.#now.selection): Transaction {
    return this.tr.setSelection(Selection.fromJSON(this.tr.doc, selection.toJSON())).scrollIntoView();
  }
}

/** The places of all parts with words between two places. Nothing if a table or something else that stays is there. */
function textParts({ doc, selection: { from, to } }: EditorState): number[] | undefined {
  const places: number[] = [];
  let stays = false;
  doc.nodesBetween(from, to, (node, at) => {
    if (node.type.name === "table" || (node.isBlock && node.isAtom)) stays = true;
    if (node.isTextblock) places.push(at);
    return !stays;
  });
  return stays || !places.length ? undefined : places;
}

const ONE_LINE = ["heading", "boxTitle"];

/** Gives a part another type. A break, or something that stands as it is written, becomes what the new one can hold. */
function retype(all: Several, at: number, name: string, attrs: object = {}): void {
  const { schema, doc } = all.now;
  const { tr } = all.now;
  const part = doc.nodeAt(at)!;
  const next = type(schema, name);
  const was = part.type.spec.code === true;
  const isCode = next.spec.code === true;
  const isLine = ONE_LINE.includes(name);
  if (part.type === next && !next.spec.attrs) return;
  const swap = (from: number, to: number, words: string | null, marks: Part["marks"] = []) => {
    const start = tr.mapping.map(at + 1 + from);
    tr.replaceWith(start, start + to - from, words === null ? type(schema, "hardBreak").create() : schema.text(words, isCode ? null : marks));
  };
  part.forEach((inner, from) => {
    if (was && !isCode) {
      for (const { index } of (inner.text ?? "").matchAll(/\n/g)) swap(from + index, from + index + 1, isLine ? " " : null);
    } else if (inner.isLeaf && !inner.isText && (isCode || (isLine && inner.type.name === "hardBreak"))) {
      const words = leafWords(inner);
      if (words) swap(from, from + inner.nodeSize, isLine ? " " : words, inner.marks);
      else tr.delete(tr.mapping.map(at + 1 + from), tr.mapping.map(at + 1 + from + inner.nodeSize));
    }
  });
  if (isCode) tr.removeMark(at + 1, at + 1 + tr.doc.nodeAt(at)!.content.size);
  all.add(tr.setNodeMarkup(at, next, attrs));
}

/** Takes a box away, and leaves all that was in it. Its title is a paragraph then. */
function unbox(all: Several, at: number): void {
  const { tr, schema } = all.now;
  const box = tr.doc.nodeAt(at)!;
  // Each step leaves a page that can stand, and every place in it can still be found.
  if (box.type.name === "toggle") tr.setNodeMarkup(at, type(schema, "callout"));
  if (box.firstChild?.type.name === "boxTitle") tr.setNodeMarkup(at + 1, type(schema, "paragraph"));
  const range = new NodeRange(tr.doc.resolve(at + 1), tr.doc.resolve(at + box.nodeSize - 1), tr.doc.resolve(at).depth + 1);
  all.add(tr.lift(range, range.depth - 1));
}

/** Puts a new box around what is chosen. What opens has the first part as its title. */
function box(all: Several, name: "callout" | "toggle"): void {
  all.run(wrapIn(type(all.now.schema, "callout"), NEW[name]));
  if (name === "callout") return;
  const { $from } = all.now.selection;
  const at = $from.before(around($from, "callout")!.depth);
  retype(all, at + 1, "boxTitle");
  all.add(all.now.tr.setNodeMarkup(at, type(all.now.schema, "toggle"), NEW[name]));
}

/** Takes a part out of every list and quotation. It stays in a box, unless it is the title or `leaves` it. */
function takeOut(all: Several, at: number, leaves: boolean): void {
  for (;;) {
    all.select(at + 1);
    const { $from } = all.now.selection;
    const box = holder($from);
    if (!box) return;
    if (box.node.type.name === "callout" || box.node.type.name === "toggle") {
      if ($from.parent.type.name !== "boxTitle" && !($from.parent.type.name === "paragraph" && leaves && box.node.type.name === "callout")) return;
      unbox(all, $from.before(box.depth));
      at -= 1;
      leaves = false;
      continue;
    }
    const before = all.tr.steps.length;
    const act = box.node.type.name === "listItem" ? liftListItem(box.node.type) : lift;
    if (!all.run(act) || all.tr.steps.length === before) return;
    at = all.now.selection.$from.before();
  }
}

/** Makes each part with words that is chosen something else. What it is already becomes text again. */
export const turnInto =
  (wanted: Kind): Command =>
  (state, dispatch) => {
    const parts = textParts(state);
    if (!parts) return false;
    if (!dispatch) return true;
    const kind = kindOf(state) === wanted ? "text" : wanted;
    // A heading or code in such a box is in it already.
    const isIn = holder(state.selection.$from)?.node.type.name;
    if (parts.length === 1 && ((kind === "callout" && isIn === "callout") || (kind === "quote" && isIn === "blockquote"))) {
      dispatch(state.tr);
      return true;
    }
    const all = new Several(state);
    const { schema, doc, selection } = state;
    const place = (at: number, side = 1) => all.tr.mapping.map(at, side);
    const list = { bullets: "bulletList", todo: "bulletList", numbers: "orderedList" }[kind as string];
    const lists = parts.map((at) => {
      const $at = doc.resolve(at + 1);
      const own = holder($at)?.node.type.name === "listItem" ? around($at, ...LISTS) : undefined;
      return own && $at.parent.type.name === "paragraph" ? $at.before(own.depth) : undefined;
    });
    if (list && !lists.includes(undefined)) {
      // A list stays the list that it is, with other signs.
      for (const at of new Set(lists as number[])) asList(all, at, list, kind === "todo");
    } else {
      // From the last one, so that what is taken out does not move the others.
      const leaves = kind === "text" || kind === "callout" || kind === "toggle";
      for (const at of parts.toReversed()) takeOut(all, place(at), leaves);
      const level = /^h(\d)$/.exec(kind)?.[1];
      const name = level ? "heading" : kind === "code" ? "codeBlock" : "paragraph";
      const stays = (at: number) => (kind === "callout" || kind === "quote") && ["heading", "codeBlock"].includes(doc.nodeAt(at)!.type.name);
      for (const at of parts) if (!stays(at)) retype(all, place(at), name, level ? { level: Number(level) } : {});
      if (kind === "callout" || kind === "toggle") {
        all.select(place(parts[0]!) + 1, place(parts.at(-1)!) + 1);
        box(all, kind);
      } else if (list || kind === "quote") {
        all.select(place(parts[0]!) + 1, place(parts.at(-1)!) + 1);
        all.run(list ? wrapInList(type(schema, list)) : wrapIn(type(schema, "blockquote")));
        const own = around(all.now.selection.$from, ...LISTS);
        if (kind === "todo" && own) asList(all, all.now.selection.$from.before(own.depth), list!, true);
      }
    }
    all.select(place(selection.from), place(selection.to));
    dispatch(all.end());
    return true;
  };

function asList(all: Several, at: number, name: string, isTodo: boolean): void {
  const { tr, doc, schema } = all.now;
  const list = doc.nodeAt(at)!;
  tr.setNodeMarkup(at, type(schema, name));
  list.forEach((item, inside) => tr.setNodeAttribute(at + 1 + inside, "done", isTodo ? (item.attrs["done"] ?? false) : null));
  all.add(tr);
}

/** The address of the link in what is chosen. */
export function linkOf({ doc, selection: { from, to } }: EditorState): string | undefined {
  let href: string | undefined;
  doc.nodesBetween(from, to, (node) => {
    const own = node.marks.find(({ type }) => type.name === "link");
    href ??= own && String(own.attrs["href"]);
  });
  return href;
}

/** Gives the chosen words a link, or takes it away. A link that is only partly chosen changes as a whole. */
export const link =
  (href: string | null): Command =>
  (state, dispatch) => {
    const { selection, schema, tr, doc } = state;
    if (selection.empty || !(selection instanceof TextSelection)) return false;
    const type = schema.marks["link"]!;
    let [from, to] = [selection.from, selection.to];
    doc.nodesBetween(from, to, (node, at) => {
      if (!node.isTextblock) return true;
      let [start, end, mark] = [0, 0, null as Part["marks"][number] | null];
      const widen = () => {
        if (mark && at + 1 + start < selection.to && at + 1 + end > selection.from) [from, to] = [Math.min(from, at + 1 + start), Math.max(to, at + 1 + end)];
      };
      node.forEach((inner, place) => {
        const own = type.isInSet(inner.marks) ?? null;
        if (own !== null && mark?.eq(own)) end = place + inner.nodeSize;
        else {
          widen();
          [start, end, mark] = [place, place + inner.nodeSize, own];
        }
      });
      widen();
      return false;
    });
    tr.removeMark(from, to, type);
    if (href) tr.addMark(from, to, type.create({ href }));
    dispatch?.(tr.scrollIntoView());
    return true;
  };

/** An address as a person writes it. Without its beginning, it is a page of the web. */
export const addressFrom = (words: string): string | null => {
  const address = words.trim();
  if (!address || /\s/.test(address)) return null;
  if (OUTSIDE.test(address)) return address;
  return /^[a-z][a-z0-9+.-]*:(?!\d)/i.test(address) ? null : `https://${address}`;
};

/** Ticks a to-do, or takes the tick away. */
export const tick: Command = (state, dispatch) => {
  const { $from } = state.selection;
  const item = around($from, "listItem");
  if (!item || item.node.attrs["done"] === null) return false;
  dispatch?.(state.tr.setNodeAttribute($from.before(item.depth), "done", !item.node.attrs["done"]));
  return true;
};

/** Gives the box with this number another colour. */
export const setTone =
  (number: number, color: Color): Command =>
  (state, dispatch) => {
    const part = state.doc.maybeChild(number);
    if (part?.type.name !== "callout") return false;
    const at = placeOf(state.doc, number);
    dispatch?.(state.tr.setNodeAttribute(at, "word", colored(String(part.attrs["word"]), color)).setNodeAttribute(at, "tone", color));
    return true;
  };

/** From the title, one goes on in the part. Nothing is written where nobody sees it: below a closed part, the words behind
 * the cursor stand below it. */
export const fromTitle: Command = (state, dispatch) => {
  const { $from, $to } = state.selection;
  if ($from.parent.type.name !== "boxTitle" || !$from.sameParent($to)) return false;
  const box = $from.node(-1);
  const at = $from.before(-1);
  if (!$from.parent.content.size && box.childCount === 1) return turnInto(kindOf(state)!)(state, dispatch);
  const goesIn = box.type.name === "callout" || box.childCount === 1 || isOpenAt(state, at);
  const { tr } = state;
  const line = type(state.schema, "paragraph").create(null, $from.parent.content.cut($to.parentOffset));
  tr.delete($from.pos, $from.end());
  const place = goesIn ? tr.mapping.map($from.after()) : tr.mapping.map(at + box.nodeSize);
  tr.insert(place, Fragment.from(line));
  dispatch?.(tr.setSelection(TextSelection.create(tr.doc, place + 1)).scrollIntoView());
  return true;
};

/** Chooses the part of the page with this number, for whatever is done to it next. */
export const choose =
  (number: number): Command =>
  (state, dispatch) => {
    const { doc, tr } = state;
    const part = doc.maybeChild(number);
    if (!part) return false;
    const at = placeOf(doc, number);
    const near = part.isAtom ? NodeSelection.create(doc, at) : Selection.near(doc.resolve(at + 1));
    dispatch?.(tr.setSelection(near));
    return true;
  };
/** Chooses a part, if not all that is chosen lies in it already. In a list, the item with the cursor is what turns. */
export const chooseOnly =
  (number: number): Command =>
  (state, dispatch) => {
    const { $from, $to } = state.selection;
    // Of whole parts that are selected, the act is for all.
    const isWhole = !$from.depth && !$to.depth && !(state.selection instanceof NodeSelection) && $from.index(0) <= number && $to.index(0) > number;
    const isInside = isWhole || ($from.depth > 0 && $to.depth > 0 && $from.index(0) === number && $to.index(0) === number);
    return !isInside && choose(number)(state, dispatch);
  };

/** Where the part with this number begins. */
export function placeOf(doc: Part, number: number): number {
  let place = 0;
  for (let before = 0; before < number; before++) place += doc.child(before).nodeSize;
  return place;
}

/** Puts the parts from this number to before `end` before another one, or last. This is what dragging does. */
export const carry =
  (from: number, to: number, end = from + 1): Command =>
  (state, dispatch) => {
    const { doc, tr } = state;
    const first = unseenIn(doc);
    if (from < first || end > doc.childCount || to < first || to > doc.childCount || (to >= from && to <= end)) return false;
    const [at, until] = [placeOf(doc, from), placeOf(doc, end)];
    const parts = doc.slice(at, until).content;
    tr.delete(at, until);
    const place = tr.mapping.map(placeOf(doc, to));
    tr.insert(place, parts);
    const isWhole = !state.selection.$from.depth && state.selection.from === at && state.selection.to === until;
    tr.setSelection(isWhole ? state.selection.map(tr.doc, StepMap.offset(place - at)) : Selection.near(tr.doc.resolve(Math.min(place + 1, tr.doc.content.size))));
    dispatch?.(tr.scrollIntoView());
    return true;
  };

/** The parts of the page that are chosen, from this number up to before that one, and where they stand. */
function chosen({ doc, selection }: EditorState): { first: number; end: number; from: number; to: number } | undefined {
  const { $from, $to } = selection;
  const first = $from.index(0);
  const end = Math.max(first + 1, $to.depth ? $to.index(0) + 1 : $to.index(0));
  if (first >= doc.childCount || isUnseen(doc.child(first))) return undefined;
  const from = $from.posAtIndex(first, 0);
  let to = from;
  for (let at = first; at < end; at++) to += doc.child(at).nodeSize;
  return { first, end, from, to };
}

/** Moves what is chosen above the part before it, or below the one behind it. */
export const move =
  (by: -1 | 1): Command =>
  (state, dispatch) => {
    const own = chosen(state);
    const other = own && state.doc.maybeChild(by < 0 ? own.first - 1 : own.end);
    if (!own || !other || isUnseen(other)) return false;
    // The other one goes to the other side. So the cursor and what moves stay as they are.
    const { tr } = state;
    if (by < 0) tr.insert(own.to, other).delete(own.from - other.nodeSize, own.from);
    else tr.delete(own.to, own.to + other.nodeSize).insert(own.from, other);
    const step = by < 0 ? -other.nodeSize : other.nodeSize;
    const { from, to } = state.selection;
    const [$from, $to] = [tr.doc.resolve(from + step), tr.doc.resolve(to + step)];
    // Whole parts that are selected begin and end between parts, and stay so.
    tr.setSelection($from.depth || $to.depth || state.selection instanceof NodeSelection ? TextSelection.between($from, $to) : state.selection.map(tr.doc, StepMap.offset(step)));
    dispatch?.(tr.scrollIntoView());
    return true;
  };

export const duplicate: Command = (state, dispatch) => {
  const own = chosen(state);
  if (!own) return false;
  dispatch?.(state.tr.insert(own.to, seenIn(state.doc.slice(own.from, own.to).content)).scrollIntoView());
  return true;
};

export const remove: Command = (state, dispatch) => {
  const own = chosen(state);
  if (!own) return false;
  const tr = state.tr.delete(own.from, own.to);
  if (!tr.doc.lastChild || isUnseen(tr.doc.lastChild)) tr.insert(own.from, type(state.schema, "paragraph").create());
  dispatch?.(tr.setSelection(Selection.near(tr.doc.resolve(own.from))).scrollIntoView());
  return true;
};

/** Puts a block where words such as `/table` stand. It comes below, if there are other words in the same part. */
export const insert =
  (block: BlockName, asked: { from: number; to: number }): Command =>
  (state, dispatch) => {
    const all = new Several(state);
    all.add(all.now.tr.delete(asked.from, asked.to));
    const { schema } = state;
    const empty = () => type(schema, "paragraph").create();
    const $at = all.now.doc.resolve(asked.from);
    if ($at.parent.content.size) {
      const below = $at.after(1);
      all.add(all.now.tr.insert(below, empty()));
      all.select(below + 1);
    } else all.select($at.pos);
    if (block !== "line" && block !== "table") {
      if (kindOf(all.now) !== block) all.run(turnInto(block));
    } else {
      if (kindOf(all.now) !== "text") all.run(turnInto("text"));
      const { $from } = all.now.selection;
      const at = $from.before();
      if (block === "line") {
        all.add(all.now.tr.replaceWith(at, $from.after(), [type(schema, "horizontalRule").create(), empty()]));
        all.select(at + 2);
      } else {
        const row = (name: string) => type(schema, "tableRow").create(null, Array.from({ length: 3 }, () => type(schema, name).create(null, empty())));
        all.add(all.now.tr.replaceWith(at, $from.after(), type(schema, "table").create(null, [row("tableHeader"), row("tableCell"), row("tableCell")])));
        all.select(at + 4);
      }
    }
    dispatch?.(all.end());
    return true;
  };

// ---- Tables ----

/** The table with the cursor, where it begins, and in which row and column the cursor is. */
export function inTable({ selection: { $from } }: EditorState): { table: Part; at: number; row: number; column: number } | undefined {
  const own = around($from, "table");
  return own && $from.depth > own.depth + 1 ? { table: own.node, at: $from.before(own.depth), row: $from.index(own.depth), column: $from.index(own.depth + 1) } : undefined;
}

/** Puts another table in the place of this one, with the cursor in one of its cells. */
function exchange({ tr, schema }: EditorState, own: { table: Part; at: number }, rows: readonly Part[], row: number, column: number): Transaction {
  const table = type(schema, "table").create(own.table.attrs, rows);
  tr.replaceWith(own.at, own.at + own.table.nodeSize, table);
  return tr.setSelection(Selection.near(tr.doc.resolve(placeIn(table, own.at, row, column)))).scrollIntoView();
}
/** Where the words of a cell begin. */
function placeIn(table: Part, at: number, row: number, column: number): number {
  let place = at + 2;
  for (let before = 0; before < row; before++) place += table.child(before).nodeSize;
  for (let before = 0; before < column; before++) place += table.child(row).child(before).nodeSize;
  return place + 2;
}
const emptyCell = (like: Part): Part => like.type.create({}, like.type.schema.nodes["paragraph"]!.create());

/** One more row below this one, or one more column behind it. */
export const grow =
  (what: "row" | "column"): Command =>
  (state, dispatch) => {
    const own = inTable(state);
    if (!own) return false;
    const rows = own.table.content.content;
    const body = type(state.schema, "tableCell");
    const more =
      what === "row"
        ? rows.toSpliced(own.row + 1, 0, rows[0]!.type.create(null, rows[0]!.content.content.map((cell) => body.create({ side: cell.attrs["side"] }, emptyCell(cell).content))))
        : rows.map((row) => row.type.create(row.attrs, row.content.content.toSpliced(own.column + 1, 0, emptyCell(row.lastChild ?? body.create()))));
    dispatch?.(exchange(state, own, more, own.row + Number(what === "row"), what === "row" ? 0 : own.column + 1));
    return true;
  };

export const shrink =
  (what: "row" | "column"): Command =>
  (state, dispatch) => {
    const own = inTable(state);
    if (!own) return false;
    const rows = own.table.content.content;
    if (what === "row" ? own.row === 0 : rows[0]!.childCount < 2) return false;
    const less = what === "row" ? rows.toSpliced(own.row, 1) : rows.map((row) => row.type.create(row.attrs, row.content.content.toSpliced(own.column, 1)));
    dispatch?.(exchange(state, own, less, Math.min(own.row, less.length - 1), what === "row" ? own.column : Math.max(0, own.column - 1)));
    return true;
  };

/** Goes to the next cell or the one before. Behind the last one, a new row begins. */
export const cellBeside =
  (by: -1 | 1): Command =>
  (state, dispatch) => {
    const own = inTable(state);
    if (!own) return false;
    let [row, column] = [own.row, own.column + by];
    if (column < 0) column = (own.table.maybeChild(--row)?.childCount ?? 0) - 1;
    else if (column >= own.table.child(row).childCount) [row, column] = [row + 1, 0];
    if (row < 0) return false;
    if (row >= own.table.childCount) return grow("row")(state, dispatch);
    const { tr } = state;
    dispatch?.(tr.setSelection(Selection.near(tr.doc.resolve(placeIn(own.table, own.at, row, column)))).scrollIntoView());
    return true;
  };

/** Takes the words out of the cells that are chosen, and leaves the cells. Only for a choice over several. */
export const emptyCells: Command = (state, dispatch) => {
  const { $from, $to, from, to } = state.selection;
  const [one, other] = [around($from, "table"), around($to, "table")];
  if (!one || one.node !== other?.node || $from.sharedDepth(to) > one.depth + 1) return false;
  const { tr } = state;
  state.doc.nodesBetween(from, to, (node, at) => {
    if (!node.isTextblock) return true;
    const inside = at + 1;
    tr.delete(tr.mapping.map(Math.max(from, inside)), tr.mapping.map(Math.min(to, inside + node.content.size)));
    return false;
  });
  dispatch?.(tr.setSelection(Selection.near(tr.doc.resolve(from))).scrollIntoView());
  return true;
};

/** Cells for the rows of a table that lost some, such as by writing over a choice. Nothing if every row has as many. */
export function evenRows(before: Part, { doc, tr, schema }: EditorState): Transaction | null {
  // A table that nobody changed stays as it is written.
  const old = new Set(before.content.content);
  doc.forEach((top, at) => {
    if (old.has(top)) return;
    const look = (table: Part, start: number) => {
      const rows = table.content.content;
      const wide = Math.max(...rows.map(({ childCount }) => childCount));
      let end = start + 1;
      for (const row of rows) {
        end += row.nodeSize;
        const kind = row.firstChild?.type ?? type(schema, "tableCell");
        const more = Array.from({ length: wide - row.childCount }, () => kind.create(null, type(schema, "paragraph").create()));
        if (more.length) tr.insert(tr.mapping.map(end - 1), more);
      }
    };
    if (top.type.name === "table") look(top, at);
    else top.descendants((node, inside) => (node.type.name === "table" ? (look(node, at + 1 + inside), false) : true));
  });
  return tr.docChanged ? tr : null;
}

/** Goes to the cell below. Below the last row, one writes on behind the table. */
export const cellBelow: Command = (state, dispatch) => {
  const own = inTable(state);
  if (!own) return false;
  const { tr } = state;
  if (own.row + 1 < own.table.childCount) {
    const column = Math.min(own.column, own.table.child(own.row + 1).childCount - 1);
    dispatch?.(tr.setSelection(Selection.near(tr.doc.resolve(placeIn(own.table, own.at, own.row + 1, column)))).scrollIntoView());
    return true;
  }
  const behind = own.at + own.table.nodeSize;
  if (tr.doc.resolve(behind).nodeAfter?.type.name !== "paragraph") tr.insert(behind, type(state.schema, "paragraph").create());
  dispatch?.(tr.setSelection(TextSelection.create(tr.doc, behind + 1)).scrollIntoView());
  return true;
};

/** A new line in the same part. A heading, a title and a cell have only one line, so nothing happens there. */
export const lineBreak: Command = (state, dispatch) => {
  const { $from } = state.selection;
  if (ONE_LINE.includes($from.parent.type.name) || around($from, "table")) return true;
  if (!$from.parent.isTextblock || $from.parent.type.spec.code) return false;
  dispatch?.(state.tr.replaceSelectionWith(type(state.schema, "hardBreak").create()).scrollIntoView());
  return true;
};

/** Puts a link to a page in the place of the sign and the words behind it, if they still stand there. */
export const putLink =
  (written: string, asked: { sign: string; from: number; to: number; query: string }): Command =>
  (state, dispatch) => {
    const { doc, tr } = state;
    if (asked.to > doc.content.size || doc.textBetween(asked.from, asked.to, "\n", "\ufffc") !== `${asked.sign}${asked.query}`) return false;
    const marks = doc.resolve(asked.to).marks();
    tr.replaceWith(asked.from, asked.to, [state.schema.nodes["mention"]!.create({ text: written }, null, marks), state.schema.text(" ", marks)]);
    dispatch?.(tr.setSelection(TextSelection.create(tr.doc, asked.from + 2)).scrollIntoView());
    return true;
  };
