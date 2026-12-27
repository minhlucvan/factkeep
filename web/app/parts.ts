import { useEffect, useReducer, useRef, useState } from "react";

import { useSpace } from "./using.tsx";

/** A long answer in parts. Each part begins where the one before it ends. When something new comes, all of them are asked
 * again, and the last whole answer stays until then. `ask` gives the question for the part that begins there. `isOpen` says
 * how many parts more than wanted are read, because the last one ends in the middle of something. */
export function useParts<Part extends { next?: string | null }>(ask: (next?: string | null) => string, isOpen?: (parts: readonly Part[], wanted: number) => boolean): { parts: readonly Part[] | undefined; why: unknown; more: (() => void) | undefined; isAsking: boolean } {
  const { answers } = useSpace();
  const [, tell] = useReducer((turn: number) => turn + 1, 0);
  const [wanted, setWanted] = useState(1);
  const parts: Part[] = [];
  const questions: string[] = [];
  let why: unknown;
  let isAsking = false;
  let next: string | null | undefined;
  do {
    const question = ask(next);
    questions.push(question);
    const told = answers.read(question);
    why ??= told.why;
    // The server says what each question brings. A Rust test compares that with `client/shapes.ts`.
    const part = told.answer?.value as Part | undefined;
    if (!part) {
      isAsking = true;
      break;
    }
    parts.push(part);
    next = part.next;
  } while (next && (parts.length < wanted || isOpen?.(parts, wanted)));

  const all = questions.join("\n");
  useEffect(() => {
    const ends = all.split("\n").map((question) => answers.watch(question, tell));
    return () => ends.forEach((end) => end());
  }, [answers, all]);

  const whole = useRef<readonly Part[]>(undefined);
  useEffect(() => {
    if (!isAsking) whole.current = parts;
  });
  const shown = isAsking ? whole.current : parts;
  return { parts: shown, why, more: shown?.at(-1)?.next ? () => setWanted(shown.length + 1) : undefined, isAsking };
}

/** The answers to several questions of one kind. One that fails is left out, because the others still help. When something
 * new comes, the answers from before stay until it is here. */
export function useAll<Value>(questions: readonly string[]): { values: Value[]; isAsking: boolean } {
  const { answers } = useSpace();
  const [, tell] = useReducer((turn: number) => turn + 1, 0);
  const all = questions.join("\n");
  useEffect(() => {
    const ends = all.split("\n").filter(Boolean).map((question) => answers.watch(question, tell));
    return () => ends.forEach((end) => end());
  }, [answers, all]);
  const told = questions.map((question) => answers.read(question));
  return { values: told.flatMap(({ answer }) => (answer ? [answer.value as Value] : [])), isAsking: told.some(({ answer, why }) => !answer && why === undefined) };
}
