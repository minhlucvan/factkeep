import type { JSONContent } from "@tiptap/core";
import { closeHistory } from "@tiptap/pm/history";
import type { Node as Part } from "@tiptap/pm/model";
import { Plugin, PluginKey, type Command, type EditorState, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";

import { isSame } from "../suggested.ts";
import { placeOf } from "./acts.ts";
import { asLinks, type Links } from "./links.ts";
import { chosenParts, PartsSelection } from "./parts.ts";
import { isUnseen, schema, wordsOf } from "./schema.ts";
import { shownIn } from "./tabs.ts";

/** Parts that somebody asked other words for, by the words that they had then. */
export type Wanted = { thread: string; words: string; hasAnswer: boolean };
/** Where they are now: from the part with this number to before that one. */
export type Found = { thread: string; from: number; to: number; hasAnswer: boolean };
type Own = { wanted: readonly Wanted[]; found: readonly Found[]; places: Map<string, HTMLElement> };
const KEY = new PluginKey<Own>("other words");

/** What stands for a part without words, such as a line or a picture. An answer cannot give it back, so nobody asks about it. */
const NO_WORDS = "\uFFFC";
/** A part stays the same until somebody writes in it. */
const read = new WeakMap<Part, string>();
const saidIn = (part: Part): string => {
  const words = read.get(part) ?? (wordsOf(part).trim() || (part.type.name === "paragraph" ? "" : NO_WORDS));
  read.set(part, words);
  return words;
};
const joined = (parts: readonly Part[]): string => parts.map(saidIn).filter(Boolean).join("\n\n");

/** The words of the parts that are selected, as an agent is asked about them. Nothing if there is more than words. */
export function wordsAsked(state: EditorState): string {
  const now = chosenParts(state);
  const words = now ? joined(state.doc.content.content.slice(now.from, now.to)) : "";
  return words.includes(NO_WORDS) ? "" : words;
}

/** Where these words are whole parts. If they are nowhere, or in two places, nobody can tell which are meant. */
function placeIn(doc: Part, words: string): { from: number; to: number } | undefined {
  const parts = doc.content.content;
  const found: { from: number; to: number }[] = [];
  for (let from = 0; from < parts.length; from++) {
    if (isUnseen(parts[from]!) || !saidIn(parts[from]!)) continue;
    for (let to = from + 1; to <= parts.length; to++) {
      const said = joined(parts.slice(from, to));
      if (isSame(said, words)) {
        found.push({ from, to });
        break;
      }
      if (said.length > words.length) break;
    }
  }
  return found.length === 1 ? found[0] : undefined;
}
const look = (doc: Part, wanted: readonly Wanted[]): Found[] =>
  wanted.flatMap(({ thread, words, hasAnswer }) => {
    const place = placeIn(doc, words);
    return place ? [{ thread, ...place, hasAnswer }] : [];
  });

export const wants = (state: EditorState, wanted: readonly Wanted[]): Transaction => state.tr.setMeta(KEY, wanted).setMeta("addToHistory", false);
export const foundIn = (state: EditorState): readonly Found[] => KEY.getState(state)?.found ?? [];
/** The element below these parts, in which the app draws what was suggested. */
export const elementOf = (state: EditorState, thread: string): HTMLElement | undefined => KEY.getState(state)?.places.get(thread);

/** Has a place below each part that somebody asked other words for. */
export const suggesting = (): Plugin<Own> =>
  new Plugin<Own>({
    key: KEY,
    state: {
      init: () => ({ wanted: [], found: [], places: new Map() }),
      apply(tr, own) {
        const wanted = (tr.getMeta(KEY) as readonly Wanted[] | undefined) ?? own.wanted;
        if (wanted === own.wanted && !tr.docChanged) return own;
        const found = look(tr.doc, wanted);
        return { wanted, found, places: new Map(found.map(({ thread }) => [thread, own.places.get(thread) ?? place()])) };
      },
    },
    props: {
      decorations(state) {
        const { found, places } = KEY.getState(state)!;
        if (!found.length) return null;
        const shown = shownIn(state);
        const marks = found
          .filter(({ from, to }) => from >= shown.from && to <= shown.to)
          .map(({ thread, to }) => Decoration.widget(placeOf(state.doc, to), () => places.get(thread)!, { key: thread, side: -1, ignoreSelection: true, stopEvent: () => true }));
        return DecorationSet.create(state.doc, marks);
      },
    },
  });
/** Only a browser draws. */
function place(): HTMLElement {
  if (typeof document === "undefined") return undefined as unknown as HTMLElement;
  const dom = document.createElement("div");
  dom.contentEditable = "false";
  dom.dataset["suggested"] = "";
  return dom;
}

/** Puts these words in the place of the parts that a thread is about, as one step. */
export const takeIn =
  (thread: string, doc: JSONContent, links: Links | undefined): Command =>
  (state, dispatch) => {
    const place = foundIn(state).find((one) => one.thread === thread);
    const parts = schema.nodeFromJSON(asLinks(doc, links)).content.content.filter((part) => !isUnseen(part));
    if (!place || !joined(parts)) return false;
    const [from, to] = [placeOf(state.doc, place.from), placeOf(state.doc, place.to)];
    const tr = closeHistory(state.tr).replaceWith(from, to, parts);
    dispatch?.(chosenParts(state) ? tr.setSelection(PartsSelection.of(tr.doc, place.from, place.from + parts.length)) : tr);
    return true;
  };
