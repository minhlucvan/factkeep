import type { EditorState } from "@tiptap/pm/state";

import { BLOCKS, kindOf, type Block } from "./acts.ts";

/** Longer words behind the sign are a sentence. */
const LONGEST = 20;
const ASKED = new RegExp(`(?:^|\\s)(?:/((?:[^\\s/][^/]{0,${LONGEST - 1}})?)|@([^\\s@]*))$`);

/** What a person asks for with a `/`, for blocks, or an `@`, for a page. The sign begins at `from`. */
export type Asked = { sign: "/" | "@"; from: number; to: number; query: string };

/** What stands behind such a sign before the cursor, if it asks for a menu. */
export function slash(state: EditorState): Asked | undefined {
  const { $from, empty } = state.selection;
  const kind = kindOf(state);
  if (!empty || !kind || kind === "code") return undefined;
  const before = $from.parent.textBetween(0, $from.parentOffset, "\n", "\ufffc");
  const found = ASKED.exec(before);
  const query = found?.[1] ?? found?.[2];
  return query === undefined ? undefined : { sign: found?.[1] === undefined ? "@" : "/", from: $from.pos - query.length - 1, to: $from.pos, query };
}

/** The blocks that a person may mean. Those whose name begins so stand first. */
export function found(query: string): readonly Block[] {
  const wanted = query.toLowerCase().trim();
  const begins = (words: string) => ` ${words.toLowerCase().replaceAll("-", " ")}`.includes(` ${wanted.replaceAll("-", " ")}`);
  const named = BLOCKS.filter(({ name }) => begins(name));
  return [...named, ...BLOCKS.filter((one) => !named.includes(one) && begins(`${one.also ?? ""} ${one.says ?? ""}`))];
}
