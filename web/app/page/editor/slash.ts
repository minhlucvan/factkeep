import type { EditorState } from "@tiptap/pm/state";

import { BLOCKS, kindOf, type Block } from "./acts.ts";

/** Longer words behind the sign are a sentence. */
const LONGEST = 20;
/** Two brackets begin a link as it is written. The title behind them can have spaces. */
const BRACKETS = /(?<!!)\[\[([^[\]|\n\ufffc]{0,60})$/;
const ASKED = new RegExp(`(?:^|\\s)(?:/((?:[^\\s/][^/]{0,${LONGEST - 1}})?)|@([^\\s@]*))$`);

/** What a person asks for with a `/`, for blocks, or with an `@` or two brackets, for a page. The sign begins at `from`. */
export type Asked = { sign: "/" | "@" | "[["; from: number; to: number; query: string };

/** What stands behind such a sign before the cursor, if it asks for a menu. */
export function slash(state: EditorState): Asked | undefined {
  const { $from, empty } = state.selection;
  const kind = kindOf(state);
  if (!empty || !kind || kind === "code") return undefined;
  const before = $from.parent.textBetween(0, $from.parentOffset, "\n", "\ufffc");
  const title = BRACKETS.exec(before)?.[1];
  if (title !== undefined) return { sign: "[[", from: $from.pos - title.length - 2, to: $from.pos, query: title };
  const found = ASKED.exec(before);
  const query = found?.[1] ?? found?.[2];
  return query === undefined ? undefined : { sign: found?.[1] === undefined ? "@" : "/", from: $from.pos - query.length - 1, to: $from.pos, query };
}

type Offered = Pick<Block, "name" | "says" | "also">;
/** The blocks that a person may mean. Those whose name begins so stand first. */
export function found<One extends Offered = Block>(query: string, all: readonly One[] = BLOCKS as readonly Offered[] as readonly One[]): readonly One[] {
  const wanted = query.toLowerCase().trim();
  const begins = (words: string) => ` ${words.toLowerCase().replaceAll("-", " ")}`.includes(` ${wanted.replaceAll("-", " ")}`);
  const named = all.filter(({ name }) => begins(name));
  return [...named, ...all.filter((one) => !named.includes(one) && begins(`${one.also ?? ""} ${one.says ?? ""}`))];
}
