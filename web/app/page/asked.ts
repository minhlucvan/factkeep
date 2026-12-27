import type { Agents, Under } from "../../client/shapes.ts";

/** The one that starts all agents that have no window of their own. */
export const ADMIN = "agents/admin";

export const underOf = (page: string): string => `/api/page/under ${JSON.stringify({ page })}`;

type One = Agents["agents"][number];
/** Admin starts it, so nobody has to open a window for it. */
const isStarted = (one: One | undefined): boolean => one?.approved !== undefined && !one.seat.window;
const isHere = (agents: Agents, name: string): boolean => agents.agents.some(({ agent, quiet, stands }) => agent === name && !quiet && stands !== "out");

/** Who can answer, and whoever is likely to do it soon comes first, because a person mostly takes the first. */
export function answerers(agents: Agents): One[] {
  const admin = isHere(agents, ADMIN);
  const far = (one: One) => (!one.quiet ? 0 : admin && isStarted(one) ? 1 : 2);
  return agents.agents.filter(({ stands }) => stands !== "out").sort((one, other) => far(one) - far(other));
}

/** What a question waits for. `start` names the agent that a person has to start. */
export type Waits = { is: "read" | "dropped" | "soon" | "by admin" } | { is: "start"; start: string };
export function waitsFor(one: Pick<Under["questions"][number], "stage" | "for" | "quiet">, agents: Agents): Waits {
  if (one.stage === "claimed") return { is: "read" };
  if (one.stage === "dropped") return { is: "dropped" };
  const byAdmin = isStarted(agents.agents.find(({ agent }) => agent === one.for));
  if (byAdmin) return isHere(agents, ADMIN) ? { is: "by admin" } : { is: "start", start: ADMIN };
  return one.quiet ? { is: "start", start: one.for } : { is: "soon" };
}

/** `@writer` in a question says who answers it, and is no part of the question. */
export function named(words: string, agents: readonly One[]): { to?: string; question: string } {
  for (const found of words.matchAll(/(^|\s)@([\w-]+)/g)) {
    const to = agents.find(({ agent }) => agent.slice(agent.lastIndexOf("/") + 1).toLowerCase() === found[2]?.toLowerCase())?.agent;
    if (to) return { to, question: (words.slice(0, found.index) + (found[1] ?? "") + words.slice(found.index + found[0].length)).replace(/ {2,}/g, " ").trim() };
  }
  return { question: words.trim() };
}
