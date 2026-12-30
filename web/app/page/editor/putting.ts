import { closeHistory } from "@tiptap/pm/history";
import type { Node as Part } from "@tiptap/pm/model";
import { Plugin, PluginKey, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

import { linkTo } from "./links.ts";
import { isUnseen, schema } from "./schema.ts";

/** Keeps a file as a page below the one that is written. If it does not come, the error says why to the person, and with
 * `isForAll` that no other would come either. */
export type PutFile = (file: File, stop: AbortSignal) => Promise<{ key: string; title: string }>;
export type Given = { files: readonly File[]; folders: readonly string[] };
/** One line beside the text. It is no part of the page, so nothing half can be saved. */
type Line = { dom: HTMLElement; say: (words: readonly string[], isOver: boolean) => void };
type View = { readonly state: EditorState; dispatch: (tr: Transaction) => void };

const PUTTING = new PluginKey<DecorationSet>("putting");
type Said = { id: number; at: number; dom: HTMLElement } | { gone: number };

/** Where files are on their way. The places move with the text, whoever changes it. */
export const putting = new Plugin<DecorationSet>({
  key: PUTTING,
  state: {
    init: () => DecorationSet.empty,
    apply(tr, was) {
      const all = was.map(tr.mapping, tr.doc);
      const said = tr.getMeta(PUTTING) as Said | undefined;
      if (!said) return all;
      if ("gone" in said) return all.remove(all.find(undefined, undefined, ({ id }) => id === said.gone));
      return all.add(tr.doc, [Decoration.widget(said.at, said.dom, { id: said.id, key: `putting ${said.id}`, side: 1, ignoreSelection: true, stopEvent: () => true })]);
    },
  },
  props: { decorations: (state) => PUTTING.getState(state) },
});

export const whereIs = (state: EditorState, id?: number): number[] => (PUTTING.getState(state)?.find(undefined, undefined, (one) => id === undefined || one["id"] === id) ?? []).map(({ from }) => from);

/** The place between two parts of the page that fits: below the part in which this is, or above it if it is empty. */
function placeFor(doc: Part, at: number): number {
  const $at = doc.resolve(Math.min(at, doc.content.size));
  const top = $at.depth ? $at.node(1) : undefined;
  const isEmpty = top?.type.name === "paragraph" && !top.content.size;
  let place = !top ? $at.pos : isEmpty ? $at.before(1) : $at.after(1);
  // The properties and the title stay first.
  doc.forEach((part, from) => {
    if ((isUnseen(part) || part.type.name === "titleLine") && from >= place && from === 0) place = part.nodeSize;
  });
  return place;
}

const many = (name: string, more: number): string => (more ? `${name} and ${more} more` : name);

/** Puts files in, one after the other, and a link to each when it is there. */
export class Puts {
  readonly #view: View;
  readonly #put: PutFile;
  readonly #line: (close: () => void) => Line;
  readonly #say: (words: string) => void;
  readonly #stop = new AbortController();
  #count = 0;

  constructor(view: View, put: PutFile, line: (close: () => void) => Line, say: (words: string) => void) {
    this.#view = view;
    this.#put = put;
    this.#line = line;
    this.#say = say;
  }

  /** The person leaves the page, and there is no text any more. */
  end(): void {
    this.#stop.abort();
  }

  async take({ files, folders }: Given, at = this.#view.state.selection.from): Promise<void> {
    if (!files.length && !folders.length) return;
    const id = ++this.#count;
    const close = () => this.#stop.signal.aborted || this.#view.dispatch(this.#view.state.tr.setMeta(PUTTING, { gone: id } satisfies Said));
    const line = this.#line(close);
    const { signal } = this.#stop;
    const bad = folders.map((name) => `${name} is a folder, and a page takes only files. Open it and drop the files in it.`);
    line.say(bad, true);
    this.#view.dispatch(this.#view.state.tr.setMeta(PUTTING, { id, at: placeFor(this.#view.state.doc, at), dom: line.dom } satisfies Said));
    for (const [turn, file] of files.entries()) {
      const more = files.length - turn - 1;
      line.say([...bad, `Putting in ${files.length > 1 ? `${turn + 1} of ${files.length}: ` : ""}${file.name}…`], false);
      try {
        const made = await this.#put(file, signal);
        if (signal.aborted) return this.#say(`${made.title} lies below the page. You left before the page could link to it.${more ? ` ${more} more were not put in.` : ""}`);
        this.#link(id, made);
      } catch (why) {
        if (signal.aborted) return this.#say(`${many(file.name, more)} ${more ? "were" : "was"} not put in, because you left the page first.`);
        const { message: says, isForAll = false } = why as Error & { isForAll?: boolean };
        bad.push(`${many(file.name, isForAll ? more : 0)} ${isForAll && more ? "are" : "is"} not here. ${says}`);
        if (isForAll) break;
      }
    }
    if (bad.length) line.say(bad, true);
    else close();
  }

  #link(id: number, { key, title }: { key: string; title: string }): void {
    const { state } = this.#view;
    // Without a place its text was deleted meanwhile, and the end of the page is left.
    const place = placeFor(state.doc, whereIs(state, id)[0] ?? state.doc.content.size);
    const line = schema.nodes["paragraph"]!.create(null, schema.nodes["mention"]!.create({ text: linkTo(key, title) }));
    this.#view.dispatch(closeHistory(state.tr.insert(place, line)));
  }
}

/** The line as the page shows it. A screen reader hears it, and what did not come stays until someone closes it. */
export function lineBeside(close: () => void): Line {
  const dom = document.createElement("div");
  dom.setAttribute("class", "putting");
  dom.setAttribute("role", "status");
  dom.contentEditable = "false";
  return {
    dom,
    say(words, isOver) {
      const lines = words.map((one) => {
        const line = document.createElement("p");
        line.textContent = one;
        return line;
      });
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = "Close";
      button.addEventListener("click", close);
      dom.replaceChildren(...lines, ...(isOver ? [button] : []));
    },
  };
}

/** Lets a person choose files of their computer. */
export function chooseFiles(onFiles: (given: Given) => void): void {
  const box = document.createElement("input");
  box.type = "file";
  box.multiple = true;
  box.addEventListener("change", () => onFiles({ files: [...(box.files ?? [])], folders: [] }));
  box.click();
}
