import { useCallback, useEffect, useRef } from "react";

import type { Thread } from "../../client/shapes.ts";
import { reveal } from "./aim.ts";
import { passageIn, rangesOf } from "../threads.ts";

/** What holds words itself. A list or a cell can hold a paragraph, and then only that one counts. */
const partOf = (words: Node): HTMLElement | null => words.parentElement?.closest<HTMLElement>("p, h1, h2, h3, h4, h5, h6, li, td, th, pre, summary") ?? null;
const text = (): HTMLElement | null => document.getElementById("doc");

/** The words on the screen, each part with its pieces. */
function partsNow(): Text[][] {
  const root = text();
  if (!root) return [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const parts = new Map<HTMLElement, Text[]>();
  while (walker.nextNode()) {
    const words = walker.currentNode as Text;
    const part = partOf(words);
    // What other pages say there is no word of this one.
    if (!part || !root.contains(part) || part.closest("[data-part]")) continue;
    const pieces = parts.get(part);
    if (pieces) pieces.push(words);
    else parts.set(part, [words]);
  }
  return [...parts.values()];
}

/** Where each of these threads has its words on the screen now. */
function placesOf(threads: readonly Thread[]): Map<string, Range> {
  const found = new Map<string, Range>();
  const parts = partsNow();
  for (const { thread, at } of threads) {
    const passage = passageIn(at);
    if (!passage) continue;
    const places = parts.flatMap((pieces) => {
      const place = rangesOf(pieces.map(({ data }) => data), passage);
      return place ? [{ pieces, ...place }] : [];
    });
    const { before = "" } = passage;
    // The same words can stand in two parts, and what stands before them tells which.
    const near = places.find(({ pieces, from: [piece, at] }) => before && (pieces.slice(0, piece).map(({ data }) => data).join("") + pieces[piece]!.data.slice(0, at)).endsWith(before)) ?? places[0];
    if (!near) continue;
    const range = document.createRange();
    range.setStart(near.pieces[near.from[0]]!, near.from[1]);
    range.setEnd(near.pieces[near.to[0]]!, near.to[1]);
    found.set(thread, range);
  }
  return found;
}

/** Marks words without a change to the text, so what is written in is never touched. An old browser marks nothing, and
 * the panel still has every thread. */
function mark(name: "comment" | "comment-now", ranges: readonly Range[]): void {
  const all = (globalThis as { CSS?: { highlights?: HighlightRegistry } }).CSS?.highlights;
  if (!all) return;
  if (ranges.length) all.set(name, new Highlight(...ranges));
  else all.delete(name);
}

const isAt = (range: Range, x: number, y: number): boolean => [...range.getClientRects()].some((one) => x >= one.left && x <= one.right && y >= one.top && y <= one.bottom);
const LONG = 1400;

export type Marks = {
  /** Where the words of a thread stand now, if they are there. */
  placeOf: (thread: string) => Range | undefined;
  /** Goes to the words of a thread and shows them for a moment. Gives whether they are there. */
  show: (thread: string) => boolean;
};

/** Marks the words of these threads in the text of the page. A press on them opens their thread, and so do Alt and Enter
 * with the cursor in them. `takes` says that the thread gets the keyboard: whoever pressed into a text to write goes on
 * there. */
export function useMarks(threads: readonly Thread[], onOpen: (thread: string, takes: boolean) => void): Marks {
  const places = useRef<Map<string, Range>>(new Map());
  const open = useRef(onOpen);
  useEffect(() => {
    open.current = onOpen;
  });
  useEffect(() => {
    if (!threads.length) return undefined;
    let next = 0;
    const look = () => {
      next = 0;
      places.current = placesOf(threads);
      mark("comment", [...places.current.values()]);
    };
    // The text comes later than the page, and changes while somebody writes.
    const changes = new MutationObserver(() => (next ||= requestAnimationFrame(look)));
    changes.observe(document.getElementById("page") ?? document.body, { childList: true, subtree: true, characterData: true });
    look();
    const press = (event: MouseEvent) => {
      const on = event.target as Element;
      if (event.button || !text()?.contains(on) || on.closest("a") || !getSelection()?.isCollapsed) return;
      const hit = [...places.current].find(([, range]) => isAt(range, event.clientX, event.clientY));
      if (hit) open.current(hit[0], !on.closest("[contenteditable=true]"));
    };
    const key = (event: KeyboardEvent) => {
      const { focusNode, focusOffset } = getSelection() ?? {};
      if (event.key !== "Enter" || !event.altKey || !focusNode || !text()?.contains(focusNode)) return;
      const hit = [...places.current].find(([, range]) => range.isPointInRange(focusNode, focusOffset ?? 0));
      if (!hit) return;
      // The text has a use of its own for these keys.
      event.preventDefault();
      event.stopPropagation();
      open.current(hit[0], true);
    };
    document.addEventListener("click", press);
    document.addEventListener("keydown", key, true);
    return () => {
      changes.disconnect();
      cancelAnimationFrame(next);
      document.removeEventListener("click", press);
      document.removeEventListener("keydown", key, true);
      places.current = new Map();
      mark("comment", []);
    };
  }, [threads]);
  const placeOf = useCallback((thread: string) => places.current.get(thread), []);
  const show = useCallback((thread: string) => {
    const range = places.current.get(thread);
    const part = range?.startContainer.parentElement;
    if (!range || !part) return false;
    reveal(part);
    part.scrollIntoView({ block: "center" });
    showNow(range);
    setTimeout(() => showNow(undefined), LONG);
    return true;
  }, []);
  return { placeOf, show };
}

/** Marks these words more strongly, such as those that a person comments on now. */
export const showNow = (range: Range | undefined): void => mark("comment-now", range ? [range] : []);

/** So much of what stands before the chosen words tells them apart from equal ones. */
const BEFORE = 20;
export type Chosen = { quote: string; before: string; range: Range };
/** The words that were chosen last in the text. A press on a button takes the choice away, so it is remembered. */
export function useChosen(): () => Chosen | undefined {
  const last = useRef<Chosen>(undefined);
  useEffect(() => {
    const look = () => {
      const selection = getSelection();
      if (!selection?.rangeCount || !text()?.contains(selection.anchorNode) || selection.anchorNode?.parentElement?.closest("[data-part]")) return;
      if (selection.isCollapsed) return void (last.current = undefined);
      const range = selection.getRangeAt(0).cloneRange();
      const start = partOf(range.startContainer);
      // A comment is about words of one part.
      if (!start?.contains(range.endContainer)) return void (last.current = undefined);
      const lead = range.cloneRange();
      lead.selectNodeContents(start);
      lead.setEnd(range.startContainer, range.startOffset);
      const quote = range.toString().trim();
      last.current = quote ? { quote, before: lead.toString().slice(-BEFORE), range } : undefined;
    };
    document.addEventListener("selectionchange", look);
    return () => document.removeEventListener("selectionchange", look);
  }, []);
  return useCallback(() => last.current, []);
}
