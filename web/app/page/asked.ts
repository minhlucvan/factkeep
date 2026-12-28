import { Refusal } from "../../client/wire.ts";
import type { Agents, AtWork, Under } from "../../client/shapes.ts";
import { whoCanCome } from "../coming.ts";

/** The one that starts all agents that have no window of their own. */
export const ADMIN = "agents/admin";

export const underOf = (page: string): string => `/api/page/under ${JSON.stringify({ page })}`;

type One = Agents["agents"][number];
/** Admin starts it, so nobody has to open a window for it. */
const isStarted = (one: One | undefined): boolean => one?.approved !== undefined && !one.seat.window;
const isHere = (agents: Agents, name: string): boolean => agents.agents.some(({ agent, quiet, stands }) => agent === name && !quiet && stands !== "out");

/** Who can answer, and whoever is likely to do it soon comes first, because a person mostly takes the first. */
export function answerers(agents: Agents, pages: AtWork["agents"]): One[] {
  const admin = isHere(agents, ADMIN);
  // Admin looks after the others, and answers only if nobody else does.
  const far = (one: One) => (one.agent === ADMIN ? 3 : !one.quiet ? 0 : admin && isStarted(one) ? 1 : 2);
  return whoCanCome(agents.agents, pages).sort((one, other) => far(one) - far(other));
}

/** A command that waits for work asks at least every 100 seconds. An agent that was silent for longer may work, or be closed. */
const SILENT = 2 * 60_000;

/** What a question waits for. `start` names the agent that a person has to start, and `heard` when it was last there, if
 * nobody can know whether it still is. */
export type Waits = { is: "read" | "dropped" | "soon" | "by admin" } | { is: "start"; start: string; heard?: string };
export function waitsFor(one: Pick<Under["questions"][number], "stage" | "for" | "quiet">, agents: Agents, now: number = Date.now()): Waits {
  if (one.stage === "claimed") return { is: "read" };
  if (one.stage === "dropped") return { is: "dropped" };
  const byAdmin = isStarted(agents.agents.find(({ agent }) => agent === one.for));
  if (byAdmin) {
    if (!isHere(agents, ADMIN)) return { is: "start", start: ADMIN };
    const heard = agents.agents.find(({ agent }) => agent === ADMIN)?.heard_at;
    return heard && now - Date.parse(heard) > SILENT ? { is: "start", start: ADMIN, heard } : { is: "by admin" };
  }
  return one.quiet ? { is: "start", start: one.for } : { is: "soon" };
}

/** Where a person just typed an `@` that begins a word, and so asks who can answer. */
export function askedAt(was: string, now: string, caret: number): number | undefined {
  const at = caret - 1;
  return now.length > was.length && now[at] === "@" && !/\S/.test(now[at - 1] ?? "") ? at : undefined;
}
/** The question without that `@` and what was begun behind it, once somebody is chosen. */
export function withoutAt(words: string, at: number): string {
  const before = words.slice(0, at);
  const after = words.slice(at).replace(/^@[\w-]*/, "");
  return before + (/\s$/.test(before) || !before ? after.replace(/^ /, "") : after);
}

/** `@writer` in a question says who answers it, and is no part of the question. */
export function named(words: string, agents: readonly One[]): { to?: string; question: string } {
  for (const found of words.matchAll(/(^|\s)@([\w-]+)/g)) {
    const to = agents.find(({ agent }) => agent.slice(agent.lastIndexOf("/") + 1).toLowerCase() === found[2]?.toLowerCase())?.agent;
    if (to) return { to, question: (words.slice(0, found.index) + (found[1] ?? "") + words.slice(found.index + found[0].length)).replace(/ {2,}/g, " ").trim() };
  }
  return { question: words.trim() };
}

/** Someone does what an answer says. The first line is the name of the work. What a person gives in the app always needs
 * the yes of a person. Nothing comes back if nobody said what to do. */
export function workFrom({ question, version }: Pick<Under["questions"][number], "question" | "version">, to: string, words: string) {
  const goal = words.trim();
  const title = goal.split("\n")[0]!.trim().slice(0, 200);
  return title ? { question, saw: version, for: to, title, goal, needs_yes: true as const } : undefined;
}

/** Whether an answer can go into the page. The server refuses nothing for a lock and leaves it to the app. */
export const mayPut = (frame: { locked?: true }, { answer, kept }: { answer?: unknown; kept: unknown }): boolean => !!answer && kept === null && !frame.locked;

/** Whether the server said that something changed meanwhile. If no answer came, nobody told the person of anything new. */
export const isMoved = (why: unknown): boolean => why instanceof Refusal && why.status === 409;
