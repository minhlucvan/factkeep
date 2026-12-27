import { useEffect, useReducer, useRef, useState } from "react";

import type { RowGroup } from "../../client/shapes.ts";
import { useSpace } from "../using.tsx";
import type { Rows } from "./asked.ts";

/** The groups have names of people, and one has none. */
const UNCLEAR = "unclear";
const partOf = (name: string | null): string => (name === null ? "none" : `named ${name}`);

export type Shown = {
  /** All parts that were read, as one answer. */
  value: Rows | undefined;
  why: unknown;
  isAsking: boolean;
  /** Reads more of a group, of the pages that are not clear, or more groups. */
  more: (of: { group: string | null } | "unclear" | "groups") => void;
  questions: readonly string[];
};

/** The answer to a question about a folder, with as many parts of each group as a person wanted. The last whole answer
 * stays until the next one is here. `ask` gives the question for the part that begins at a cursor. */
export function useRows(ask: ((cursor?: string) => string) | null): Shown {
  const { answers } = useSpace();
  const [, tell] = useReducer((turn: number) => turn + 1, 0);
  const first = ask?.() ?? "";
  const [kept, setWanted] = useState<{ of: string; parts: Record<string, number> }>({ of: first, parts: {} });
  // Another question begins with one part of each again.
  const wanted = kept.of === first ? kept.parts : {};
  const questions: string[] = [];
  let why: unknown;
  let isAsking = !ask;
  const read = (cursor?: string): Rows | undefined => {
    if (!ask) return undefined;
    const question = ask(cursor);
    questions.push(question);
    const told = answers.read(question);
    why ??= told.why;
    if (!told.answer) isAsking ||= cursor === undefined || told.why === undefined;
    // The server says what each question brings. A Rust test compares that with `client/shapes.ts`.
    return told.answer?.value as Rows | undefined;
  };
  /** Goes on from a cursor as often as somebody wanted more of this. */
  const further = <Part,>(name: string, start: Part, next: (part: Part) => string | null | undefined, find: (rows: Rows) => Part | undefined, join: (all: Part, part: Part) => Part): Part => {
    let all = start;
    for (let count = wanted[name] ?? 0; count > 0; count--) {
      const cursor = next(all);
      const answer = cursor ? read(cursor) : undefined;
      const part = answer && find(answer);
      if (!part) break;
      all = join(all, part);
    }
    return all;
  };

  const begun = read();
  let value: Rows | undefined;
  if (begun) {
    const whole = further("groups", begun, ({ next }) => next, (rows) => rows, (all, part) => ({ ...all, next: part.next ?? null, groups: [...all.groups, ...part.groups] }));
    const groups = whole.groups.map((group) =>
      further<RowGroup>(partOf(group.name), group, ({ next }) => next, (rows) => rows.groups.find(({ name }) => name === group.name), (all, { rows, next }) => ({ name: all.name, count: all.count, rows: [...all.rows, ...rows], ...(next && { next }) })),
    );
    const unclear = whole.unclear && further(UNCLEAR, whole.unclear, ({ next }) => next, (rows) => rows.unclear, (all, { rows, next }) => ({ count: all.count, rows: [...all.rows, ...rows], ...(next && { next }) }));
    value = { ...whole, groups, ...(unclear && { unclear }) };
  }

  const all = questions.join("\n");
  useEffect(() => {
    const ends = all.split("\n").filter(Boolean).map((question) => answers.watch(question, tell));
    return () => ends.forEach((end) => end());
  }, [answers, all]);
  const last = useRef<Rows>(undefined);
  useEffect(() => {
    if (!isAsking) last.current = value;
  });
  const more: Shown["more"] = (of) => {
    const name = typeof of === "string" ? of : partOf(of.group);
    setWanted({ of: first, parts: { ...wanted, [name]: (wanted[name] ?? 0) + 1 } });
  };
  return { value: isAsking ? last.current : value, why, isAsking, more, questions };
}
