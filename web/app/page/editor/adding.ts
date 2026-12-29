import type { Node as Part } from "@tiptap/pm/model";
import { closeHistory } from "@tiptap/pm/history";
import { Selection, TextSelection, type Command, type Transaction } from "@tiptap/pm/state";

import type { PartOf } from "../../folder/index.tsx";
import { isUnseen } from "./schema.ts";

const isPlain = (node: Part | null | undefined): boolean => node?.type.name === "paragraph";

/** Puts a part in the place of these words. It stands by itself in the page: between what stands before and after them, or
 * below the list or the box that they are in. The cursor comes to the line below it. */
export const putPart =
  (part: PartOf, asked: { from: number; to: number }): Command =>
  ({ tr, schema }, dispatch) => {
    tr.delete(asked.from, asked.to);
    const $at = tr.doc.resolve(asked.from);
    let place = asked.from;
    if ($at.depth > 0) {
      const top = $at.node(1);
      const isAlone = $at.depth === 1 && isPlain(top);
      if (isAlone && !top.content.size) {
        place = $at.before(1);
        tr.delete(place, $at.after(1));
      } else if (isAlone && $at.parentOffset > 0 && $at.parentOffset < top.content.size) {
        tr.split(asked.from);
        place = asked.from + 1;
      } else place = isAlone && $at.parentOffset === 0 ? $at.before(1) : $at.after(1);
    }
    const node = schema.nodes["part"]!.create(part);
    tr.insert(place, node);
    const below = place + node.nodeSize;
    if (!isPlain(tr.doc.resolve(below).nodeAfter)) tr.insert(below, schema.nodes["paragraph"]!.create());
    tr.setSelection(TextSelection.create(tr.doc, below + 1));
    dispatch?.(closeHistory(tr).scrollIntoView());
    return true;
  };

const partAt = (doc: Part, at: number): Part | undefined => {
  const node = at >= 0 && at < doc.content.size ? doc.nodeAt(at) : null;
  return node?.type.name === "part" ? node : undefined;
};

/** Changes what the part at this place says. */
export const changePart =
  (at: number, what: Partial<PartOf>): Command =>
  ({ doc, tr }, dispatch) => {
    const part = partAt(doc, at);
    if (!part) return false;
    dispatch?.(closeHistory(tr.setNodeMarkup(at, undefined, { ...part.attrs, ...what })));
    return true;
  };

/** Moves the part at this place above what stands before it, or below what comes after it. */
export const movePart =
  (at: number, by: -1 | 1): Command =>
  ({ doc, tr }, dispatch) => {
    const part = partAt(doc, at);
    if (!part) return false;
    const $at = doc.resolve(at);
    const other = by < 0 ? $at.nodeBefore : doc.resolve(at + part.nodeSize).nodeAfter;
    // A heading that is a tab ends what one sees here.
    if (!other || isUnseen(other) || other.attrs["tab"]) return false;
    tr.delete(at, at + part.nodeSize).insert(by < 0 ? at - other.nodeSize : at + other.nodeSize, part);
    dispatch?.(closeHistory(tr));
    return true;
  };

/** Takes the part at this place off the page. What it showed stays where it is. */
export const takeOff =
  (at: number): Command =>
  ({ doc, tr, schema }, dispatch) => {
    const part = partAt(doc, at);
    if (!part) return false;
    tr.delete(at, at + part.nodeSize);
    if (!tr.doc.lastChild || isUnseen(tr.doc.lastChild)) tr.insert(tr.doc.content.size, schema.nodes["paragraph"]!.create());
    dispatch?.(closeHistory(near(tr, at)));
    return true;
  };

const near = (tr: Transaction, at: number): Transaction => tr.setSelection(Selection.near(tr.doc.resolve(Math.min(at, tr.doc.content.size)), -1));
