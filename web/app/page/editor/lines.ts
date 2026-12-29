import type { Node as Part } from "@tiptap/pm/model";
import { Selection, TextSelection, type Command, type EditorState, type Transaction } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";

import { placeOf } from "./acts.ts";
import { schema, unseenIn } from "./schema.ts";
import { shownIn } from "./tabs.ts";

const isHeading = (part: Part | undefined | null): part is Part => part?.type.name === "heading";
const isLine = (part: Part | undefined | null): boolean => part?.type.name === "paragraph" && !part.childCount;
/** Whether nothing stands below this heading. One that is smaller belongs to it, so there is something. */
const isBare = (part: Part, next: Part | undefined): boolean => isHeading(part) && (!next || (isHeading(next) && (!!next.attrs["tab"] || (!part.attrs["tab"] && next.attrs["level"] <= part.attrs["level"]))));

/** The same parts with an empty line below each heading that has nothing there, as in a page of a template. A stored text
 * cannot have such a line, and nobody has to save it. */
export const withLines = (parts: readonly Part[]): Part[] => parts.flatMap((part, at) => (isBare(part, parts[at + 1]) ? [part, schema.nodes["paragraph"]!.create()] : [part]));

/** The line below this heading, if it is empty: whoever begins to write means that one. */
export const lineOf = (doc: Part, heading: number): boolean => isHeading(doc.maybeChild(heading)) && isLine(doc.maybeChild(heading + 1));

/** Puts the cursor below the part with this number: at its end, or into a line there if it has no words or nothing comes
 * after it. */
export const lineBelow =
  (above: number): Command =>
  ({ doc, tr }, dispatch) => {
    const part = doc.maybeChild(above);
    if (!part) return false;
    const end = placeOf(doc, above + 1);
    const next = doc.maybeChild(above + 1);
    const isLast = !next || !!next.attrs["tab"];
    const inIt = !isHeading(part) && (!isLast || isLine(part)) ? Selection.findFrom(doc.resolve(end), -1, true) : null;
    if (inIt && inIt.from > end - part.nodeSize) tr.setSelection(inIt);
    else {
      tr.insert(end, schema.nodes["paragraph"]!.create());
      tr.setSelection(TextSelection.create(tr.doc, end + 1));
    }
    dispatch?.(tr.scrollIntoView());
    return true;
  };

/** The part above this height, among those that one sees. */
function partAbove(view: EditorView, y: number): number | undefined {
  const { from, to } = shownIn(view.state);
  let above: number | undefined;
  for (let at = Math.max(from, unseenIn(view.state.doc)); at < to; at++) {
    const dom = view.nodeDOM(placeOf(view.state.doc, at));
    if (dom instanceof HTMLElement && dom.getBoundingClientRect().bottom <= y) above = at;
  }
  return above;
}

/** The part above a press beside all parts: in a gap before a heading, or in the free space below the text. The browser
 * would choose the nearest words, and that can be the heading. A press on words has none. The
 * editor calls every press handled, so that says nothing here. */
export function gapAt(view: EditorView, { target, button, clientY }: Pick<MouseEvent, "target" | "button" | "clientY">): number | undefined {
  const own = view.dom;
  if (button || !(target instanceof HTMLElement)) return undefined;
  const isBelow = target !== own && target.contains(own) && clientY > own.getBoundingClientRect().bottom;
  if (target !== own && !isBelow) return undefined;
  const above = partAbove(view, clientY);
  return above !== undefined && (isBelow || isHeading(view.state.doc.maybeChild(above + 1))) ? above : undefined;
}

/** A press belongs to the place where the button went down. What stands above the text can change its height before it
 * comes up, and then something else is there. */
export class PressBeside {
  #above: { at: number; part: Part } | undefined;
  constructor(
    readonly state: () => EditorState,
    readonly dispatch: (tr: Transaction) => void,
  ) {}

  down(above: number | undefined): void {
    const part = above === undefined ? null : this.state().doc.maybeChild(above);
    this.#above = part ? { at: above!, part } : undefined;
  }
  /** `isPress`: no words were chosen with it. */
  up(isPress: boolean): boolean {
    const above = this.#above;
    this.#above = undefined;
    if (!above || !isPress) return false;
    const { doc } = this.state();
    // Others can have written above it in the meantime.
    const now = doc.content.content.indexOf(above.part);
    return lineBelow(now < 0 ? above.at : now)(this.state(), this.dispatch);
  }
}
