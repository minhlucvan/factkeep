import type { NodeViewRenderer } from "@tiptap/core";
import type { ResolvedPos } from "@tiptap/pm/model";
import { Plugin, type EditorState } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";

import { hiddenIn } from "../../../client/plain.ts";
import type { Doc } from "../../../client/shapes.ts";
import { isFileLine } from "../../file-line.ts";
import { noteOn, wordsOfItem, type SeenNotes } from "../../handed.ts";
import { isReadLine, stepItems, stepsIn, stepsNamed } from "../../plans.ts";
import { around } from "./acts.ts";
import type { Spot } from "./menu.tsx";
import { flip } from "./opened.ts";
import { ofToggle } from "./schema.ts";
import { slash } from "./slash.ts";

/** What a part says while nobody wrote in it. */
const EMPTY = "Write, or type / for blocks";
const emptyIn = ($at: ResolvedPos): string | undefined => {
  const { parent } = $at;
  if (parent.type.name === "boxTitle") return $at.node(-1).type.name === "toggle" ? "Toggle" : "Title";
  return { heading: "Heading", paragraph: EMPTY }[parent.type.name];
};

/** What there is to know about each step of a plan. It is drawn beside the text, and nobody can write in it. */
export type Beside = readonly (readonly string[])[];
const NOTHING: Doc = { type: "" };
function noteBeside(notes: readonly string[], drawnAs = "beside-step"): HTMLElement {
  const note = document.createElement("p");
  note.setAttribute("class", drawnAs);
  note.contentEditable = "false";
  note.textContent = notes.join(" ");
  return note;
}

/** What an agent saw for a box. It is no part of the text, which is the order. */
function seenBeside({ words, isBad }: { words: string; isBad: boolean }): HTMLElement {
  return noteBeside([words], isBad ? "seen bad" : "seen");
}

/** What the page draws beside its own parts, as the design does: which lists are to-dos, and what an empty part says. */
export function looks(state: EditorState, writes: boolean, moved: ReadonlySet<number> = new Set(), isPlan = false, beside: Beside = [], seen: SeenNotes = new Map()): Decoration[] {
  const {
    doc,
    selection: { $from },
  } = state;
  const all: Decoration[] = [];
  const parts = isPlan ? ((doc.toJSON() as Doc).content ?? []) : [];
  const steps = isPlan ? stepsIn(parts) : undefined;
  if (beside.some((notes) => notes.length)) {
    const items = stepItems(parts);
    // While someone adds or takes away a step, a note could stand at a wrong one.
    if (items.length === beside.length)
      doc.forEach((list, at, index) => {
        list.forEach((_, within, nth) => {
          const notes = beside[items.indexOf(parts[index]?.content?.[nth] ?? NOTHING)] ?? [];
          if (notes.length) all.push(Decoration.widget(at + 1 + within + list.child(nth).nodeSize - 1, () => noteBeside(notes), { side: 1, ignoreSelection: true, key: notes.join(" ") }));
        });
      });
  }
  doc.descendants((node, at) => {
    if (node.type.name === "bulletList" && node.firstChild?.attrs["done"] !== null) all.push(Decoration.node(at, at + node.nodeSize, { "data-type": "taskList" }));
    if (seen.size && node.type.name === "listItem" && node.attrs["done"] !== null) {
      const note = noteOn(wordsOfItem(node.toJSON() as Doc), seen);
      if (note) all.push(Decoration.widget(at + 1 + (node.firstChild?.nodeSize ?? 0), () => seenBeside(note), { side: -1, ignoreSelection: true, key: `seen ${note.words}` }));
    }
    if (node.type.name === "paragraph" && node.childCount === 1 && isFileLine(node.toJSON() as Doc)) all.push(Decoration.node(at, at + node.nodeSize, { class: "file-line" }));
    if (steps && node.type.name === "paragraph") {
      const line = node.textBetween(0, node.content.size, " ", " ");
      if (isReadLine(line)) {
        all.push(Decoration.node(at, at + node.nodeSize, { class: "read-line" }));
        for (const { from, to, step } of stepsNamed(line, steps)) all.push(Decoration.inline(at + 1 + from, at + 1 + to, { nodeName: "a", class: "to-step", "data-step": steps[step]! }));
      }
    }
    if (node.isText) {
      if (node.marks.some(({ type, attrs }) => type.name === "value" && moved.has(Number(attrs["cite"])))) all.push(Decoration.inline(at, at + node.nodeSize, { class: "new" }));
      // Nobody sees these, and some turn what stands behind them around. In an element of its own each turns only itself.
      for (const { from, to } of hiddenIn(node.text!)) {
        all.push(Decoration.widget(at + from, () => document.createTextNode("\uFFFD"), { side: -1, ignoreSelection: true, key: "hidden" }));
        all.push(Decoration.inline(at + from, at + to, { nodeName: "bdi" }));
      }
    }
    return true;
  });
  const { parent } = $from;
  const empty = writes && $from.depth > 0 && !parent.content.size && !around($from, "table") ? emptyIn($from) : undefined;
  if (empty) all.push(Decoration.node($from.before(), $from.after(), { class: "is-empty", "data-placeholder": empty }));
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

export const drawn = (writes: () => boolean, moved: () => ReadonlySet<number>, isPlan: () => boolean, beside: () => Beside, seen: () => SeenNotes): Plugin => new Plugin({ props: { decorations: (state) => DecorationSet.create(state.doc, looks(state, writes(), moved(), isPlan(), beside(), seen())) } });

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

/** A part that opens. Its button says so, and changes nothing in the page. */
export const toggleView: NodeViewRenderer = ({ node, editor, getPos, decorations }) => {
  const dom = document.createElement("div");
  const button = document.createElement("button");
  button.type = "button";
  button.contentEditable = "false";
  // While one writes, the Tab key is for the text, and a key opens it from the title.
  if (editor.isEditable) button.tabIndex = -1;
  button.setAttribute("aria-label", "What is inside");
  const inside = document.createElement("div");
  dom.append(button, inside);
  const isOpen = (all: readonly { spec?: Record<string, unknown> }[]) => all.some(({ spec }) => spec?.["isOpen"] === true);
  const show = (now: typeof node, all: Parameters<typeof isOpen>[0]) => {
    for (const [name, value] of Object.entries(ofToggle(now))) dom.setAttribute(name, value);
    if (now.attrs["tone"] === null) dom.removeAttribute("data-tone");
    button.setAttribute("aria-expanded", String(isOpen(all)));
  };
  show(node, decorations);
  // Else the browser would put the cursor beside the button.
  button.addEventListener("mousedown", (event) => event.preventDefault());
  button.addEventListener("click", () => {
    const at = getPos();
    if (at !== undefined) flip(at, editor.isEditable)(editor.state, editor.view.dispatch);
  });
  return {
    dom,
    contentDOM: inside,
    update(next, all) {
      if (next.type !== node.type) return false;
      show(next, all);
      return true;
    },
    ignoreMutation: (change) => change.type !== "selection" && !inside.contains(change.target),
    stopEvent: (event) => button.contains(event.target as Node),
  };
};
