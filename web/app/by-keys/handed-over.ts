import type { Agents, AtWork, NeedsYes, NewTask, Today } from "../../client/shapes.ts";
import { mentionsIn } from "../page/threads.ts";
import { taskOfWords, takeTasks } from "../tasks/asked.ts";

/** What goes along with the words. A page without a version goes along as it is when somebody takes the work. */
export type Along = {
  /** Whom one can name behind an `@`, and whom this person took from the list. */
  who: readonly string[];
  chosen: ReadonlyMap<string, string>;
  pages: readonly { key: string; version?: number }[];
  /** Whether the work may change only this page and what is below it. */
  isOnlyHere: boolean;
  /** The parts of the page that it is about. */
  about?: string;
};
/** So much of them goes along. The page has the rest. */
const LONGEST = 3_000;
const quoted = (about: string): string => `\n\nIt is about these words of the page:\n\n${(about.length > LONGEST ? `${about.slice(0, LONGEST)}…` : about).replace(/^/gm, "> ")}`;

/** What a person says is the work, and it is for the team unless they name somebody. Without words there is none. */
export function workOf(words: string, { who, chosen, pages, isOnlyHere, about }: Along): NewTask | undefined {
  const [named] = mentionsIn(words, who, chosen);
  // A name at the edge only says for whom it is. In the middle it is a part of the sentence.
  const said = named ? words.trim().replace(/^@[\p{L}\p{N}_-]+[\s,:]*|\s*@[\p{L}\p{N}_-]+$/gu, "").trim() : words.trim();
  if (!said) return undefined;
  const [page] = pages.length === 1 ? pages : [];
  const task = taskOfWords(said, { who: named ?? null, page: page?.key ?? null, until: null });
  return {
    ...task,
    ...(about && { goal: task.goal + quoted(about) }),
    ...(pages.length > 0 && { inputs: pages.map(({ key, version }) => ({ key, ...(version !== undefined && { version }) })) }),
    ...(page && isOnlyHere && { scope: page.key }),
  };
}

/** Whether it is sure that no agent runs that could take work. */
export const isNobodyThere = (agents: Agents["agents"] | undefined, pages: AtWork["agents"]): boolean => {
  if (!agents) return false;
  const able = new Set(takeTasks(agents, pages));
  return !agents.some(({ agent, quiet }) => able.has(agent) && !quiet);
};

/** What came out of the work in `waits` and needs a yes now, one of each. */
export function newlyDone(today: Today | undefined, waits: ReadonlySet<string>): NeedsYes[] {
  const seen = new Set<string>();
  return (today?.yes?.list ?? []).filter(({ task }) => task && waits.has(task) && !seen.has(task) && seen.add(task));
}
