import type { Editor, NodeViewRenderer } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";

import { partIn, type PartOf } from "../../folder/part-in.ts";
import type { PartActs } from "../part.tsx";
import { changePart, movePart, takeOff } from "./adding.ts";
import { anywhere } from "./tabs.ts";
import { placeOf } from "./acts.ts";

type Held = { id: number; dom: HTMLElement; node: Node; at: () => number | undefined };
const held = new WeakMap<Editor, Set<Held>>();
let count = 0;

/** A place in the text for something that the app draws. The text knows nothing of what is in it, and takes no key and no
 * press from there. */
export const partView: NodeViewRenderer = ({ node, editor, getPos }) => {
  const dom = document.createElement("div");
  dom.contentEditable = "false";
  dom.dataset["part"] = String(node.attrs["show"]);
  const own: Held = { id: ++count, dom, node, at: getPos };
  const all = held.get(editor) ?? new Set();
  held.set(editor, all.add(own));
  return {
    dom,
    update(next) {
      if (next.type !== node.type) return false;
      own.node = next;
      dom.dataset["part"] = String(next.attrs["show"]);
      return true;
    },
    stopEvent: () => true,
    ignoreMutation: () => true,
    destroy: () => void all.delete(own),
  };
};

export type Here = { id: number; dom: HTMLElement; part: PartOf; acts: PartActs };

/** The parts of a text that show other pages, each with its element and what one can do with it. */
export function partsHere(editor: Editor): Here[] {
  const run = (act: ReturnType<typeof takeOff>): boolean => !editor.isDestroyed && act(editor.state, editor.view.dispatch);
  return [...(held.get(editor) ?? [])].flatMap(({ id, dom, node, at }) => {
    const part = partIn({ type: "part", attrs: node.attrs });
    if (!part) return [];
    const from = () => at() ?? -1;
    const acts: PartActs = {
      change: (what) => run(changePart(from(), what)),
      move: (by) => run(movePart(from(), by)),
      off: () => {
        const place = from();
        if (place < 0) return undefined;
        const before = editor.state.doc.resolve(place).index(0);
        return run(takeOff(place)) ? () => putBack(editor, node, before) : undefined;
      },
    };
    return [{ id, dom, part, acts }];
  });
}

/** Puts it where it stood, whatever a person wrote meanwhile. */
function putBack(editor: Editor, node: Node, before: number): void {
  if (editor.isDestroyed) return;
  const { doc, tr } = editor.state;
  editor.view.dispatch(anywhere(tr.insert(placeOf(doc, Math.min(before, doc.childCount)), node)));
}
