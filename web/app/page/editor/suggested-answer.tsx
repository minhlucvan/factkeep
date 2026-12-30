import { useEffect, useMemo, useRef } from "react";

import type { Agents } from "../../../client/shapes.ts";
import { partsOf, Text } from "../../folder/index.tsx";
import { Waiting } from "../answer.tsx";
import { newWords, type Suggestion } from "../suggested.ts";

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

export function Answer({ one: { answer, words } }: { one: Suggestion }) {
  const inside = useRef<HTMLDivElement>(null);
  const parts = useMemo(() => (answer?.doc ? partsOf(answer.doc, "") : []), [answer]);
  useEffect(() => (inside.current ? markNew(inside.current, words) : undefined), [parts, words]);
  return (
    <div ref={inside}>
      <Text parts={parts} links={answer?.links ?? {}} />
    </div>
  );
}

/** The waiting line for a question that has no answer yet. */
export function Wait({ one, agents }: { one: { for: string; stage: string; quiet: boolean }; agents: Agents }) {
  return <Waiting one={one} agents={agents} />;
}
