import type { EditorState } from "@tiptap/pm/state";

import { BLOCKS, kindOf, type Block } from "./acts.ts";

/** Longer words behind the sign are a sentence. */
const LONGEST = 20;
const ASKED = new RegExp(`(?:^|\\s)/((?:[^\\s/][^/]{0,${LONGEST - 1}})?)$`);

/** What stands behind a `/` before the cursor, if it asks for the menu, and where the sign begins. */
export function slash(state: EditorState): { from: number; to: number; query: string } | undefined {
  const { $from, empty } = state.selection;
  const kind = kindOf(state);
  if (!empty || !kind || kind === "code") return undefined;
  const before = $from.parent.textBetween(0, $from.parentOffset, "\n", "\ufffc");
  const query = ASKED.exec(before)?.[1];
  return query === undefined ? undefined : { from: $from.pos - query.length - 1, to: $from.pos, query };
}

/** The blocks that a person may mean. Those whose name begins so stand first. */
export function found(query: string): readonly Block[] {
  const wanted = query.toLowerCase().trim();
  const begins = (words: string) => ` ${words.toLowerCase().replaceAll("-", " ")}`.includes(` ${wanted.replaceAll("-", " ")}`);
  const named = BLOCKS.filter(({ name }) => begins(name));
  return [...named, ...BLOCKS.filter((one) => !named.includes(one) && begins(`${one.also ?? ""} ${one.says ?? ""}`))];
}
