import type { Editor } from "@tiptap/core";
import { useEffect, useMemo, useRef } from "react";
import { createPortal } from "react-dom";

import type { Agents, ThreadAsked } from "../../../client/shapes.ts";
import { partsOf, Text } from "../../folder/index.tsx";
import { nameOf } from "../../words.ts";
import { Waiting } from "../answer.tsx";
import { newWords, type Suggestion } from "../suggested.ts";
import { elementOf, foundIn, wants } from "./suggesting.ts";

/** How a person asks an agent for other words, and what came of it. */
export type Suggesting = {
  all: readonly (Suggestion & { asked: readonly ThreadAsked[] })[];
  page: string;
  me: string;
  who: readonly string[];
  agents: Agents | undefined;
  /** Asks for other words for these. Gives whether that worked. */
  ask: (wish: string, about: string, mentions: string[]) => Promise<boolean>;
  /** Ends such a thread without a word about it, or opens it again. */
  end: (thread: string, isOver?: boolean) => Promise<boolean>;
  /** Which of these threads stand at their parts, so that no list says them again. */
  onPlaces: (threads: ReadonlySet<string>) => void;
};

/** Marks what is new without a change to the text, as comments do. */
const NAME = "suggested";
function markNew(inside: HTMLElement, was: string): (() => void) | undefined {
  const all = (globalThis as { CSS?: { highlights?: HighlightRegistry } }).CSS?.highlights;
  if (!all) return undefined;
  const walker = document.createTreeWalker(inside, NodeFilter.SHOW_TEXT);
  const pieces: { node: Text; at: number }[] = [];
  let now = "";
  while (walker.nextNode()) {
    const node = walker.currentNode as Text;
    pieces.push({ node, at: now.length });
    now += `${node.data}\n`;
  }
  const spot = (at: number): [Text, number] => {
    const piece = pieces.findLast((one) => one.at <= at)!;
    return [piece.node, Math.min(at - piece.at, piece.node.length)];
  };
  const ranges = newWords(was, now).map(([from, to]) => {
    const range = document.createRange();
    range.setStart(...spot(from));
    range.setEnd(...spot(to));
    return range;
  });
  const marks = all.get(NAME) ?? new Highlight();
  all.set(NAME, marks);
  for (const range of ranges) marks.add(range);
  return () => ranges.forEach((range) => marks.delete(range));
}

function Answer({ one: { answer, words } }: { one: Suggestion }) {
  const inside = useRef<HTMLDivElement>(null);
  const parts = useMemo(() => (answer?.doc ? partsOf(answer.doc, "") : []), [answer]);
  useEffect(() => (inside.current ? markNew(inside.current, words) : undefined), [parts, words]);
  return (
    <div ref={inside}>
      <Text parts={parts} links={answer?.links ?? {}} />
    </div>
  );
}

/** What agents suggest, each below the parts that it is about. */
export function Suggested({ editor, suggesting, inBar, onTake, onKeep }: { editor: Editor; suggesting: Suggesting; /** The thread whose buttons stand in the bar of what is selected. */ inBar: string | undefined; onTake: (one: Suggestion) => void; onKeep: (one: Suggestion) => void }) {
  const { all, agents, onPlaces } = suggesting;
  const { state } = editor;
  const asked = JSON.stringify(all.map(({ thread, words, answer }) => ({ thread, words, hasAnswer: answer !== undefined })));
  useEffect(() => {
    if (!editor.isDestroyed) editor.view.dispatch(wants(editor.state, JSON.parse(asked)));
  }, [editor, asked]);
  const found = foundIn(state).map(({ thread }) => thread);
  const places = found.join("\n");
  const tells = useRef(onPlaces);
  useEffect(() => void (tells.current = onPlaces));
  useEffect(() => tells.current(new Set(places.split("\n"))), [places]);
  return all.map((one) => {
    const element = found.includes(one.thread) ? elementOf(state, one.thread) : undefined;
    if (!element) return null;
    const { answer } = one;
    const names = one.asked.map(({ agent }) => nameOf(agent)).join(" and ");
    return createPortal(
      <div role="group" aria-label={answer ? `${nameOf(answer.by)} suggests other words` : `${names} was asked for other words`}>
        {answer ? <Answer one={one} /> : one.asked.map(({ agent, ...is }) => agents && <Waiting key={is.question} one={{ ...is, for: agent }} agents={agents} />)}
        <footer>
          <span className="soft" title={one.wish}>
            {answer ? nameOf(answer.by) : names}: {one.wish}
          </span>
          {answer && inBar !== one.thread && (
            <button type="button" className="main" onClick={() => onTake(one)}>
              Take it
            </button>
          )}
          {inBar !== one.thread && (
            <button type="button" onClick={() => onKeep(one)}>
              {answer ? "Keep mine" : "Never mind"}
            </button>
          )}
        </footer>
      </div>,
      element,
      one.thread,
    );
  });
}
