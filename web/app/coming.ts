import type { Agents, AtWork } from "../client/shapes.ts";

/** The agents that can come in, so that something can be asked of them or given to them. One with a yes to its handbook
 * can. One that was made by hand has no handbook, and can too. One whose handbook waits, or got a no, cannot, and whatever
 * it is given would wait for ever: `pages` says which of them have a handbook at all. */
export function whoCanCome(agents: Agents["agents"], pages: AtWork["agents"]): Agents["agents"] {
  const hasPage = new Set(pages.filter(({ version }) => version !== undefined).map(({ key }) => key));
  return agents.filter(({ agent, approved, waits, stands }) => stands !== "out" && (approved !== undefined || (waits === undefined && !hasPage.has(agent))));
}
