import type { NodeViewRenderer } from "@tiptap/core";
import { Plugin, type EditorState } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";

import { hiddenIn } from "../../../client/plain.ts";
import { around } from "./acts.ts";
import type { Spot } from "./menu.tsx";
import { slash } from "./slash.ts";

/** What a part says while nobody wrote in it. */
const EMPTY = "Write, or type / for blocks";

/** What the page draws beside its own parts, as the design does: which lists are to-dos, and what an empty part says. */
export function looks(state: EditorState, writes: boolean): Decoration[] {
  const {
    doc,
    selection: { $from },
  } = state;
  const all: Decoration[] = [];
  doc.descendants((node, at) => {
    if (node.type.name === "bulletList" && node.firstChild?.attrs["done"] !== null) all.push(Decoration.node(at, at + node.nodeSize, { "data-type": "taskList" }));
    if (node.isText) {
      // Nobody sees these, and some turn what stands behind them around. In an element of its own each turns only itself.
      for (const { from, to } of hiddenIn(node.text!)) {
        all.push(Decoration.widget(at + from, () => document.createTextNode("\uFFFD"), { side: -1, ignoreSelection: true, key: "hidden" }));
        all.push(Decoration.inline(at + from, at + to, { nodeName: "bdi" }));
      }
    }
    return true;
  });
  const { parent } = $from;
  if (writes && $from.depth && !parent.content.size && ["paragraph", "heading"].includes(parent.type.name) && !around($from, "table")) {
    all.push(Decoration.node($from.before(), $from.after(), { class: "is-empty", "data-placeholder": parent.type.name === "heading" ? "Heading" : EMPTY }));
  }
  const asked = writes && slash(state);
  if (asked) all.push(Decoration.inline(asked.from, asked.to, { nodeName: "span", class: "suggestion" }));
  return all;
}

/** Where the menu for a `/` belongs. The words from the `/` on have an element of their own, whose place is exact. */
export function placeOfSlash(view: EditorView, from: number): Spot {
  const { node } = view.domAtPos(from, 1);
  const element = node instanceof Element ? node : node.parentElement;
  return element && element !== view.dom && element.tagName === "SPAN" ? element.getBoundingClientRect() : view.coordsAtPos(from);
}

export const drawn = (writes: () => boolean): Plugin => new Plugin({ props: { decorations: (state) => DecorationSet.create(state.doc, looks(state, writes())) } });

/** An item of a list. A to-do has a box, which is no text: only a press ticks it, or the key for it. */
export const itemView: NodeViewRenderer = ({ node, editor, getPos }) => {
  const dom = document.createElement("li");
  if (node.attrs["done"] === null) return { dom, contentDOM: dom, update: (next) => next.type === node.type && next.attrs["done"] === null };
  const label = document.createElement("label");
  label.contentEditable = "false";
  const box = document.createElement("input");
  box.type = "checkbox";
  box.tabIndex = -1;
  const words = document.createElement("div");
  label.append(box);
  dom.append(label, words);
  const show = (done: boolean) => {
    dom.dataset["checked"] = String(done);
    box.checked = done;
    // It looks the same to those who may only read, as in the design. They hear that it does not answer.
    if (editor.isEditable) box.removeAttribute("aria-disabled");
    else box.setAttribute("aria-disabled", "true");
    box.setAttribute("aria-label", done ? "Done" : "Not done");
  };
  show(node.attrs["done"] === true);
  box.addEventListener("click", (event) => {
    if (!editor.isEditable) event.preventDefault();
  });
  box.addEventListener("change", () => {
    const at = getPos();
    if (at !== undefined) editor.view.dispatch(editor.state.tr.setNodeAttribute(at, "done", box.checked));
  });
  return {
    dom,
    contentDOM: words,
    update(next) {
      if (next.type !== node.type || next.attrs["done"] === null) return false;
      show(next.attrs["done"] === true);
      return true;
    },
    ignoreMutation: (change) => change.type !== "selection" && !words.contains(change.target),
    stopEvent: (event) => label.contains(event.target as Node),
  };
};
