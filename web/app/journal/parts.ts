import { useEffect, useReducer, useRef, useState } from "react";

import type { Journal } from "../../client/shapes.ts";
import { journalOf } from "../questions.ts";
import { useSpace } from "../using.tsx";
import { goesOn } from "./entries.ts";

/** So many parts more are read at most, only to know the whole number of what one folder brought. */
const FOR_THE_NUMBER = 10;

/** The journal in parts, the newest first. Each part begins where the one before it ends. When something new comes, all of
 * them are asked again, and the last whole answer stays until then. */
export function useParts(by: string | null): { parts: readonly Journal[] | undefined; why: unknown; more: (() => void) | undefined; isAsking: boolean } {
  const { answers } = useSpace();
  const [, tell] = useReducer((turn: number) => turn + 1, 0);
  const [wanted, setWanted] = useState(1);
  const parts: Journal[] = [];
  const questions: string[] = [];
  let why: unknown;
  let isAsking = false;
  let next: string | null | undefined;
  do {
    const question = journalOf(by, next);
    questions.push(question);
    const told = answers.read(question);
    why ??= told.why;
    const part = told.answer?.value as Journal | undefined;
    if (!part) {
      isAsking = true;
      break;
    }
    parts.push(part);
    next = part.next;
  } while (next && (parts.length < wanted || (goesOn(parts) && parts.length < wanted + FOR_THE_NUMBER)));

  const all = questions.join("\n");
  useEffect(() => {
    const ends = all.split("\n").map((question) => answers.watch(question, tell));
    return () => ends.forEach((end) => end());
  }, [answers, all]);

  const whole = useRef<readonly Journal[]>(undefined);
  useEffect(() => {
    if (!isAsking) whole.current = parts;
  });
  const shown = isAsking ? whole.current : parts;
  return { parts: shown, why, more: shown?.at(-1)?.next ? () => setWanted(shown.length + 1) : undefined, isAsking };
}
