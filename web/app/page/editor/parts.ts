import { closeHistory } from "@tiptap/pm/history";
import { Slice, type Node as Part, type ResolvedPos } from "@tiptap/pm/model";
import { Plugin, Selection, TextSelection, type Command, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import type { Mappable } from "@tiptap/pm/transform";

import { move, placeOf } from "./acts.ts";
import { wordsOf } from "./schema.ts";
import { shownIn } from "./tabs.ts";

/** Whole parts of a page, one after the other. It is a choice of the editor as any other, so copying, cutting and all that is
 * done to a choice works with it. */
export class PartsSelection extends Selection {
  /** Whether the last part is the one where it began, and it grows upwards. */
  readonly isUpwards: boolean;

  constructor($from: ResolvedPos, $to: ResolvedPos, isUpwards = false) {
    super(isUpwards ? $to : $from, isUpwards ? $from : $to);
    this.isUpwards = isUpwards;
    this.visible = false;
  }

  /** From the part with this number to before that one. */
  static of(doc: Part, from: number, to: number, isUpwards = false): PartsSelection {
    return new PartsSelection(doc.resolve(placeOf(doc, from)), doc.resolve(placeOf(doc, to)), isUpwards);
  }

  map(doc: Part, mapping: Mappable): Selection {
    const [$from, $to] = [doc.resolve(mapping.map(this.from, 1)), doc.resolve(mapping.map(this.to, -1))];
    return $from.depth || $to.depth || $from.pos >= $to.pos ? Selection.near($from) : new PartsSelection($from, $to, this.isUpwards);
  }

  override content(): Slice {
    return this.$from.doc.slice(this.from, this.to);
  }

  eq(other: Selection): boolean {
    return other instanceof PartsSelection && other.from === this.from && other.to === this.to;
  }

  toJSON(): object {
    return { type: "parts", anchor: this.anchor, head: this.head };
  }

  static override fromJSON(doc: Part, { anchor, head }: { anchor: number; head: number }): PartsSelection {
    return new PartsSelection(doc.resolve(Math.min(anchor, head)), doc.resolve(Math.max(anchor, head)), anchor > head);
  }

  override getBookmark() {
    const { from, to, isUpwards } = this;
    type Kept = { map: (mapping: Mappable) => Kept; resolve: (doc: Part) => Selection };
    const of = (from: number, to: number): Kept => ({
      map: (mapping) => of(mapping.map(from, 1), mapping.map(to, -1)),
      resolve: (doc) => {
        const [$from, $to] = [doc.resolve(from), doc.resolve(to)];
        return $from.depth || $to.depth || from >= to ? Selection.near($from) : new PartsSelection($from, $to, isUpwards);
      },
    });
    return of(from, to);
  }
}
Selection.jsonID("parts", PartsSelection);

type Range = { from: number; to: number };
/** The numbers of the parts that are selected: the first one, and the one behind the last. */
export const chosenParts = ({ selection }: EditorState): Range | undefined => (selection instanceof PartsSelection ? { from: selection.$from.index(0), to: selection.$to.index(0) } : undefined);

const choose = (state: EditorState, { from, to }: Range, dispatch: ((tr: Transaction) => void) | undefined, isUpwards = false): boolean => {
  const shown = shownIn(state);
  if (from < shown.from || to > shown.to || from >= to) return false;
  dispatch?.(state.tr.setSelection(PartsSelection.of(state.doc, from, to, isUpwards)));
  return true;
};

/** Selects the part with this number, or the one with the cursor. `until` takes in all from what is selected to there. */
export const take =
  (number?: number, until = false): Command =>
  (state, dispatch) => {
    const shown = shownIn(state);
    const at = Math.min(Math.max(number ?? state.selection.$from.index(0), shown.from), shown.to - 1);
    const now = until ? chosenParts(state) : undefined;
    return choose(state, now ? { from: Math.min(now.from, at), to: Math.max(now.to, at + 1) } : { from: at, to: at + 1 }, dispatch);
  };

/** All below the heading of what is selected, and the heading. After that, all of the text. */
export const nextWider: Command = (state, dispatch) => {
  const now = chosenParts(state);
  if (!now) return false;
  const shown = shownIn(state);
  const levelAt = (at: number): number => (state.doc.child(at).type.name === "heading" ? Number(state.doc.child(at).attrs["level"]) : Infinity);
  let from = now.from;
  while (from > shown.from && levelAt(from) === Infinity) from -= 1;
  const level = levelAt(from);
  let to = from + 1;
  while (level < Infinity && to < shown.to && levelAt(to) > level) to += 1;
  const isMore = level < Infinity && to >= now.to && to - from > now.to - now.from;
  return choose(state, isMore ? { from, to } : shown, dispatch);
};

/** Goes to the part above or below, or takes one more in on this side, or gives up the last one that was taken in. */
export const go =
  (by: -1 | 1, takesIn = false): Command =>
  (state, dispatch) => {
    const now = chosenParts(state);
    if (!now) return false;
    if (!takesIn) {
      const at = by < 0 ? now.from - 1 : now.to;
      return choose(state, { from: at, to: at + 1 }, dispatch);
    }
    const isOne = now.to - now.from === 1;
    const isUpwards = isOne ? by < 0 : (state.selection as PartsSelection).isUpwards;
    return choose(state, isUpwards ? { from: now.from + by, to: now.to } : { from: now.from, to: now.to + by }, dispatch, isUpwards);
  };

/** The texts in which parts are carried now. Nothing of them is saved until they are put down. */
export const carrying = new WeakSet<object>();

/** Carries what is selected, step by step. All steps of one carrying are one for whoever takes them back. */
export function pickUp(): (by: -1 | 1) => Command {
  let first: Transaction | undefined;
  return (by) => (state, dispatch) =>
    move(by)(state, dispatch && ((tr) => {
      // The history puts what belongs to an earlier step into the same one.
      if (first) tr.setMeta("appendedTransaction", first);
      else closeHistory((first = tr));
      dispatch(tr);
    }));
}

/** Puts the cursor into the first part that is selected. */
export const writeIn: Command = (state, dispatch) => {
  if (!chosenParts(state)) return false;
  dispatch?.(state.tr.setSelection(Selection.near(state.doc.resolve(state.selection.from + 1))).scrollIntoView());
  return true;
};

/** The words of what is selected. */
export const wordsIn = (state: EditorState): string => {
  const now = chosenParts(state);
  return now ? state.doc.content.content.slice(now.from, now.to).map(wordsOf).join("\n\n") : "";
};

/** Lets go, and leaves the cursor at the first part. */
export const letGo: Command = (state, dispatch) => {
  if (!chosenParts(state)) return false;
  const near = Selection.findFrom(state.doc.resolve(state.selection.from), 1, true) ?? TextSelection.atStart(state.doc);
  dispatch?.(state.tr.setSelection(near));
  return true;
};

/** Marks the parts that are selected. */
export const showsParts = new Plugin({
  props: {
    decorations(state) {
      const now = chosenParts(state);
      if (!now) return null;
      const marks: Decoration[] = [];
      state.doc.forEach((node, place, at) => {
        if (at >= now.from && at < now.to) marks.push(Decoration.node(place, place + node.nodeSize, { "data-taken": "" }));
      });
      return DecorationSet.create(state.doc, marks);
    },
  },
});
